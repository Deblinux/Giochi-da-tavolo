use crate::rules::{box_count, Position, BOX_COUNT, EDGES};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub max_depth: u32,
    pub time: Duration,
    /// 0 = nessun limite.
    pub max_nodes: u64,
    pub noise: i32,
}

const INF: i32 = 1_000_000;
const BOX_VALUE: i32 = 1000;

/// Valore per chi deve muovere: riquadri chiusi e riquadri quasi completi.
fn evaluate(p: &Position) -> i32 {
    let mut score = (p.scores().0 as i32 - p.scores().1 as i32) * BOX_VALUE;
    if p.turn == crate::Color::Black { score = -score; }
    for b in 0..BOX_COUNT {
        score += match box_count(p.edges, b) {
            3 => 15,
            2 => 3,
            _ => 0,
        };
    }
    score
}

/// Chiude subito i riquadri; altrimenti evita di lasciare riquadri a 3 lati.
fn priority(p: &Position, edge: usize) -> i32 {
    let Some(next) = p.play(edge) else { return -INF };
    let closed = i32::from(next.scores().0) + i32::from(next.scores().1)
        - i32::from(p.scores().0) - i32::from(p.scores().1);
    if closed > 0 { return BOX_VALUE * closed; }
    let mut threes = 0;
    for b in 0..BOX_COUNT {
        if next.boxes[b] == 0 && box_count(next.edges, b) == 3 { threes += 1; }
    }
    -25 * threes
}

fn ordered_edges(p: &Position) -> Vec<usize> {
    let mut moves: Vec<(i32, usize)> = (0..EDGES)
        .filter_map(|e| p.play(e).map(|_| (priority(p, e), e)))
        .collect();
    moves.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    moves.into_iter().map(|(_, e)| e).collect()
}

struct Searcher<'a> {
    stop: &'a AtomicBool,
    deadline: Instant,
    max_nodes: u64,
    nodes: u64,
    aborted: bool,
}

impl Searcher<'_> {
    fn negamax(&mut self, p: &Position, depth: u32, mut alpha: i32, beta: i32) -> i32 {
        self.nodes += 1;
        if (self.max_nodes > 0 && self.nodes > self.max_nodes)
            || (self.nodes % 64 == 0 && (self.stop.load(Ordering::Relaxed) || Instant::now() >= self.deadline))
        {
            self.aborted = true;
        }
        if self.aborted { return 0; }
        if p.is_over() || depth == 0 { return evaluate(p); }
        let mut best = -INF;
        for edge in ordered_edges(p) {
            let next = p.play(edge).expect("mossa legale");
            // chi chiude un riquadro conserva il turno: stessa prospettiva
            let value = if next.turn == p.turn {
                self.negamax(&next, depth - 1, alpha, beta)
            } else {
                -self.negamax(&next, depth - 1, -beta, -alpha)
            };
            best = best.max(value);
            alpha = alpha.max(value);
            if alpha >= beta || self.aborted { break; }
        }
        if best == -INF { evaluate(p) } else { best }
    }
}

fn random(seed: &mut u64, range: i32) -> i32 {
    if range == 0 { return 0; }
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    (*seed % (2 * range as u64 + 1)) as i32 - range
}

/// Lato scelto, `None` se la partita è finita.
pub fn search(root: &Position, limits: Limits, stop: &AtomicBool) -> Option<usize> {
    let mut moves = ordered_edges(root);
    let first = *moves.first()?;
    let mut s = Searcher {
        stop,
        deadline: Instant::now() + limits.time,
        max_nodes: limits.max_nodes,
        nodes: 0,
        aborted: false,
    };
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    let mut best = first;
    for depth in 1..=limits.max_depth.max(1) {
        let (mut alpha, mut top, mut chosen) = (-INF, -INF, first);
        for &edge in &moves {
            let next = root.play(edge).expect("mossa legale");
            let window = if limits.noise > 0 { -INF } else { alpha };
            let score = if next.turn == root.turn {
                s.negamax(&next, depth - 1, window, INF)
            } else {
                -s.negamax(&next, depth - 1, -INF, -window)
            };
            if s.aborted { return Some(best); }
            let noisy = score + if score.abs() >= BOX_VALUE { 0 } else { random(&mut seed, limits.noise) };
            if noisy > top { top = noisy; chosen = edge; }
            alpha = alpha.max(score);
        }
        best = chosen;
        moves.sort_by_key(|&m| m != best);
        if Instant::now() >= s.deadline || stop.load(Ordering::Relaxed) { break; }
    }
    Some(best)
}

/// Ricerca in un thread; lasciando cadere il valore si ferma e lo si attende.
pub struct Thinker {
    rx: Receiver<Option<usize>>,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl Thinker {
    pub fn start(root: &Position, limits: Limits, wake: impl FnOnce() + Send + 'static) -> Thinker {
        let (tx, rx) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let root = *root;
        let handle = thread::spawn(move || {
            let _ = tx.send(search(&root, limits, &flag));
            wake();
        });
        Thinker { rx, stop, handle: Some(handle) }
    }

    /// `None` finché pensa.
    pub fn poll(&self) -> Option<Option<usize>> {
        match self.rx.try_recv() {
            Ok(m) => Some(m),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(None),
        }
    }
}

impl Drop for Thinker {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

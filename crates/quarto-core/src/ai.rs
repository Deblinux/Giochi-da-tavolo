use crate::rules::{LINES, SQUARES};
use crate::{Move, Position};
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

const WIN: i32 = 100_000;
const INF: i32 = 1_000_000;

fn line_potential(p: &Position, line: &[usize; SQUARES / 4]) -> i32 {
    let mut bits = [0u8; 4];
    let mut count = 0;
    for &sq in line {
        if let Some(piece) = p.piece_at(sq) {
            bits[count] = piece;
            count += 1;
        }
    }
    if count == 0 { return 0; }
    let mut best = 0;
    for attr in 0..4 {
        let first = bits[0] >> attr & 1;
        if bits[..count].iter().all(|&v| v >> attr & 1 == first) {
            best += 1 << count;
        }
    }
    best
}

/// Valore per chi deve muovere: linee con attributi comuni.
fn evaluate(p: &Position) -> i32 {
    if p.winning_line().is_some() { return WIN; }
    let mut score = 0;
    for line in &LINES { score += line_potential(p, line); }
    // allineamenti utili a chi posa, pericolosi per chi sceglie il pezzo
    if p.pending.is_none() { score = -score; }
    score
}

fn ordered(p: &Position) -> Vec<Move> {
    let mut moves: Vec<(i32, Move)> = p.legal_moves().into_iter().map(|m| {
        let next = p.play(m).expect("mossa legale");
        let score = match next.outcome() {
            Some(crate::Outcome::Win(_)) => WIN,
            _ => if next.turn == p.turn { evaluate(&next) } else { -evaluate(&next) },
        };
        (score, m)
    }).collect();
    moves.sort_by(|a, b| b.0.cmp(&a.0));
    moves.into_iter().map(|(_, m)| m).collect()
}

struct Searcher<'a> {
    stop: &'a AtomicBool,
    deadline: Instant,
    max_nodes: u64,
    nodes: u64,
    aborted: bool,
}

impl Searcher<'_> {
    fn negamax(&mut self, p: &Position, depth: u32, mut alpha: i32, beta: i32, width: usize) -> i32 {
        self.nodes += 1;
        if (self.max_nodes > 0 && self.nodes > self.max_nodes)
            || (self.nodes % 64 == 0 && (self.stop.load(Ordering::Relaxed) || Instant::now() >= self.deadline))
        {
            self.aborted = true;
        }
        if self.aborted { return 0; }
        if let Some(o) = p.outcome() {
            return match o {
                crate::Outcome::Draw => 0,
                crate::Outcome::Win(c) => if c == p.turn.other() { -WIN - depth as i32 } else { WIN + depth as i32 },
            };
        }
        if depth == 0 { return evaluate(p); }
        let mut best = -INF;
        for m in ordered(p).into_iter().take(width) {
            let next = p.play(m).expect("mossa legale");
            let score = if next.turn == p.turn {
                self.negamax(&next, depth - 1, alpha, beta, width.max(6))
            } else {
                -self.negamax(&next, depth - 1, -beta, -alpha, width.max(6))
            };
            best = best.max(score);
            alpha = alpha.max(score);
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

/// Mossa scelta, `None` se la partita è finita.
pub fn search(root: &Position, limits: Limits, stop: &AtomicBool) -> Option<Move> {
    let mut moves = ordered(root);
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
        for &m in &moves {
            let next = root.play(m).expect("mossa legale");
            let score = if next.turn == root.turn {
                s.negamax(&next, depth - 1, alpha, INF, 10)
            } else {
                -s.negamax(&next, depth - 1, -INF, -alpha, 10)
            };
            if s.aborted { return Some(best); }
            let noisy = score + if score.abs() >= WIN { 0 } else { random(&mut seed, limits.noise) };
            if noisy > top { top = noisy; chosen = m; }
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
    rx: Receiver<Option<Move>>,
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
    pub fn poll(&self) -> Option<Option<Move>> {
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

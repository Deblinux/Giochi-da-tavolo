use crate::rules::{Color, Move, Outcome, Position, N};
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

fn segments() -> Vec<[usize; 5]> {
    let mut out = Vec::new();
    for r in 0..N {
        for c in 0..=N - 5 { out.push([0, 1, 2, 3, 4].map(|i| r * N + c + i)); }
    }
    for c in 0..N {
        for r in 0..=N - 5 { out.push([0, 1, 2, 3, 4].map(|i| (r + i) * N + c)); }
    }
    for r in 0..=N - 5 {
        for c in 0..=N - 5 {
            out.push([0, 1, 2, 3, 4].map(|i| (r + i) * N + c + i));
            out.push([0, 1, 2, 3, 4].map(|i| (r + 4 - i) * N + c + i));
        }
    }
    out
}

fn evaluate(p: &Position, segs: &[[usize; 5]]) -> i32 {
    let mut score = 0;
    for seg in segs {
        let mut white = 0;
        let mut black = 0;
        for &sq in seg {
            match p.code_at(sq) { 1 => white += 1, 2 => black += 1, _ => {} }
        }
        if white > 0 && black > 0 { continue; }
        let n = (white + black) as i32;
        if n == 0 { continue; }
        let val = n * n * n;
        score += if white > 0 { val } else { -val };
    }
    if p.turn == Color::Black { score = -score; }
    score
}

fn ordered(p: &Position, segs: &[[usize; 5]]) -> Vec<Move> {
    let mut moves: Vec<(i32, Move)> = p.legal_moves().into_iter().map(|m| {
        let next = p.play(m).expect("mossa legale");
        let score = match next.outcome() {
            Some(Outcome::Win(c)) => if c == p.turn { WIN } else { -WIN },
            _ => -evaluate(&next, segs),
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
    segs: Vec<[usize; 5]>,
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
                Outcome::Draw => 0,
                Outcome::Win(c) => if c == p.turn.other() { -WIN - depth as i32 } else { WIN + depth as i32 },
            };
        }
        if depth == 0 { return evaluate(p, &self.segs); }
        let mut best = -INF;
        for m in ordered(p, &self.segs).into_iter().take(width) {
            let next = p.play(m).expect("mossa legale");
            let score = -self.negamax(&next, depth - 1, -beta, -alpha, width.max(8));
            best = best.max(score);
            alpha = alpha.max(score);
            if alpha >= beta || self.aborted { break; }
        }
        if best == -INF { evaluate(p, &self.segs) } else { best }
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
    let segs = segments();
    let mut moves = ordered(root, &segs);
    let first = *moves.first()?;
    let mut s = Searcher {
        stop, deadline: Instant::now() + limits.time, max_nodes: limits.max_nodes,
        nodes: 0, aborted: false, segs,
    };
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    let mut best = first;
    for depth in 1..=limits.max_depth.max(1) {
        let (mut alpha, mut top, mut chosen) = (-INF, -INF, first);
        for &m in &moves {
            let next = root.play(m).expect("mossa legale");
            let score = -s.negamax(&next, depth - 1, -INF, -alpha, 10);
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
        if let Some(h) = self.handle.take() { let _ = h.join(); }
    }
}

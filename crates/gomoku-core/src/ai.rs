use crate::rules::{code, Position, SIZE};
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

const WIN: i32 = 10_000;
const INF: i32 = 1_000_000;
const DIRS: [(i32, i32); 4] = [(1, 0), (0, 1), (1, 1), (1, -1)];

/// Valore di una casa se `who` vi giocasse (contiguità + estremi aperti).
fn point_value(p: &Position, sq: usize, who: u8) -> i32 {
    let (row, col) = (sq / SIZE, sq % SIZE);
    let mut total = 0;
    for (dr, dc) in DIRS {
        let mut count = 1;
        let mut open = 0;
        for sign in [-1, 1] {
            let mut r = row as i32 + dr * sign;
            let mut c = col as i32 + dc * sign;
            loop {
                if !(0..SIZE as i32).contains(&r) || !(0..SIZE as i32).contains(&c) { break; }
                let v = p.cells[r as usize * SIZE + c as usize];
                if v == who {
                    count += 1;
                    r += dr * sign;
                    c += dc * sign;
                } else {
                    if v == 0 { open += 1; }
                    break;
                }
            }
        }
        total += match (count, open) {
            (5.., _) => WIN,
            (4, 2) => 900, (4, 1) => 100,
            (3, 2) => 100, (3, 1) => 18,
            (2, 2) => 12, (2, 1) => 2,
            _ => 0,
        };
    }
    total
}

/// Case vuote vicine alle pedine, ordinate per potenziale.
fn candidates(p: &Position, limit: usize) -> Vec<usize> {
    if p.stones == 0 { return vec![SIZE / 2 * SIZE + SIZE / 2]; }
    let own = code(p.side_to_move());
    let mut out: Vec<(i32, usize)> = Vec::new();
    for row in 0..SIZE {
        for col in 0..SIZE {
            let sq = row * SIZE + col;
            if p.cells[sq] != 0 { continue; }
            let mut near = false;
            'search: for dr in -2..=2 {
                for dc in -2..=2 {
                    let (r, c) = (row as i32 + dr, col as i32 + dc);
                    if (0..SIZE as i32).contains(&r) && (0..SIZE as i32).contains(&c)
                        && p.cells[r as usize * SIZE + c as usize] != 0
                    {
                        near = true;
                        break 'search;
                    }
                }
            }
            if near {
                let s = point_value(p, sq, own) + point_value(p, sq, code(p.side_to_move().other()));
                out.push((s, sq));
            }
        }
    }
    out.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    out.truncate(limit);
    out.into_iter().map(|(_, sq)| sq).collect()
}

struct Searcher<'a> {
    stop: &'a AtomicBool,
    deadline: Instant,
    max_nodes: u64,
    nodes: u64,
    aborted: bool,
}

impl Searcher<'_> {
    fn static_eval(&mut self, p: &Position) -> i32 {
        let own = code(p.side_to_move());
        let opp = code(p.side_to_move().other());
        let cands = candidates(p, 12);
        let mut best = 0;
        for sq in cands {
            best = best.max(point_value(p, sq, own) - point_value(p, sq, opp));
        }
        best
    }

    fn negamax(&mut self, p: &Position, depth: u32, mut alpha: i32, beta: i32, width: usize) -> i32 {
        self.nodes += 1;
        if (self.max_nodes > 0 && self.nodes > self.max_nodes)
            || (self.nodes % 64 == 0 && (self.stop.load(Ordering::Relaxed) || Instant::now() >= self.deadline))
        {
            self.aborted = true;
        }
        if self.aborted { return 0; }
        if p.winner().is_some() { return -WIN - depth as i32; }
        if p.is_full() { return 0; }
        if depth == 0 { return self.static_eval(p); }
        let mut best = -INF;
        for sq in candidates(p, width) {
            let next = p.play_sq(sq).expect("mossa legale");
            let score = -self.negamax(&next, depth - 1, -beta, -alpha, width.max(2));
            best = best.max(score);
            alpha = alpha.max(score);
            if alpha >= beta || self.aborted { break; }
        }
        if best == -INF { 0 } else { best }
    }
}

fn random(seed: &mut u64, range: i32) -> i32 {
    if range == 0 { return 0; }
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    (*seed % (2 * range as u64 + 1)) as i32 - range
}

/// Casa scelta, `None` se la partita è finita.
pub fn search(root: &Position, limits: Limits, stop: &AtomicBool) -> Option<usize> {
    let own = code(root.side_to_move());
    let opp = code(root.side_to_move().other());
    let moves = candidates(root, 24);
    if moves.is_empty() { return None; }
    if let Some(&sq) = moves.iter().find(|&&sq| point_value(root, sq, own) >= WIN) {
        return Some(sq);
    }
    let blocks: Vec<usize> = moves.iter().copied().filter(|&sq| point_value(root, sq, opp) >= WIN).collect();
    let moves = if blocks.is_empty() { moves } else { blocks };
    let mut s = Searcher {
        stop,
        deadline: Instant::now() + limits.time,
        max_nodes: limits.max_nodes,
        nodes: 0,
        aborted: false,
    };
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    let mut best = moves[0];
    for depth in 1..=limits.max_depth.max(1) {
        let (mut alpha, mut top, mut chosen) = (-INF, -INF, moves[0]);
        for &sq in &moves {
            let next = root.play_sq(sq).expect("mossa legale");
            let score = -s.negamax(&next, depth - 1, -INF, -alpha, 5);
            if s.aborted { return Some(best); }
            let noisy = score + if score.abs() >= WIN { 0 } else { random(&mut seed, limits.noise) };
            if noisy > top { top = noisy; chosen = sq; }
            alpha = alpha.max(score);
        }
        best = chosen;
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

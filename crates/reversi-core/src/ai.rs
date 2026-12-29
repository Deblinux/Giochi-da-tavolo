use crate::{Game, Position};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub max_depth: u32,
    pub time: Duration,
    /// 0 = nessun limite.
    pub max_nodes: u64,
    pub noise: i32,
    /// Con al massimo queste caselle vuote si cerca fino alla fine.
    pub endgame_empties: u32,
}

const WIN: i32 = 100_000;
const INF: i32 = 1_000_000;

#[rustfmt::skip]
const WEIGHTS: [i32; 64] = [
    100, -20, 10,  5,  5, 10, -20, 100,
    -20, -50, -2, -2, -2, -2, -50, -20,
     10,  -2,  5,  1,  1,  5,  -2,  10,
      5,  -2,  1,  0,  0,  1,  -2,   5,
      5,  -2,  1,  0,  0,  1,  -2,   5,
     10,  -2,  5,  1,  1,  5,  -2,  10,
    -20, -50, -2, -2, -2, -2, -50, -20,
    100, -20, 10,  5,  5, 10, -20, 100,
];

/// Punteggio dal punto di vista di chi ha il tratto.
fn evaluate(p: &Position) -> i32 {
    let (own, opp) = p.own_opp();
    let occupied = own | opp;
    let mut score = 0;
    for sq in 0..64 {
        let bit = 1u64 << sq;
        if occupied & bit == 0 { continue; }
        let (r, c) = (sq / 8, sq % 8);
        // le penalità vicino all'angolo valgono solo finché l'angolo è libero
        let corner = (if r < 4 { 0 } else { 7 }) * 8 + if c < 4 { 0 } else { 7 };
        let mut w = WEIGHTS[sq];
        if w < -10 && occupied >> corner & 1 != 0 { w = 5; }
        score += if own & bit != 0 { w } else { -w };
    }
    score + 8 * (p.legal_mask().count_ones() as i32 - p.opponent_mobility().count_ones() as i32)
}

fn final_score(p: &Position) -> i32 {
    let (own, opp) = p.own_opp();
    let diff = own.count_ones() as i32 - opp.count_ones() as i32;
    diff.signum() * WIN + diff
}

struct Searcher<'a> {
    stop: &'a AtomicBool,
    deadline: Instant,
    max_nodes: u64,
    nodes: u64,
    can_abort: bool,
    aborted: bool,
}

impl Searcher<'_> {
    fn negamax(&mut self, p: &Position, depth: u32, mut alpha: i32, beta: i32) -> i32 {
        self.nodes += 1;
        if self.can_abort && self.max_nodes > 0 && self.nodes > self.max_nodes { self.aborted = true; }
        if self.nodes % 256 == 0
            && (self.stop.load(Ordering::Relaxed) || (self.can_abort && Instant::now() >= self.deadline))
        {
            self.aborted = true;
        }
        if self.aborted { return 0; }
        let mask = p.legal_mask();
        if mask == 0 {
            return if p.opponent_mobility() == 0 {
                final_score(p)
            } else {
                -self.negamax(&p.pass(), depth, -beta, -alpha)
            };
        }
        if depth == 0 { return evaluate(p); }
        let mut best = -INF;
        for sq in ordered(mask) {
            let next = p.play(sq).expect("mossa legale");
            let score = -self.negamax(&next, depth - 1, -beta, -alpha);
            best = best.max(score);
            alpha = alpha.max(score);
            if alpha >= beta || self.aborted { break; }
        }
        best
    }
}

/// Mosse dalla casella più promettente alla peggiore.
fn ordered(mask: u64) -> Vec<u8> {
    let mut v: Vec<u8> = (0..64u8).filter(|&s| mask >> s & 1 != 0).collect();
    v.sort_by_key(|&s| -WEIGHTS[s as usize]);
    v
}

fn random(seed: &mut u64, range: i32) -> i32 {
    if range == 0 { return 0; }
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    (*seed % (2 * range as u64 + 1)) as i32 - range
}

pub fn search(root: &Position, limits: Limits, stop: &AtomicBool) -> Option<u8> {
    let mut moves = ordered(root.legal_mask());
    if moves.len() < 2 { return moves.pop(); }
    let mut s = Searcher {
        stop,
        deadline: Instant::now() + limits.time,
        max_nodes: limits.max_nodes,
        nodes: 0,
        can_abort: false,
        aborted: false,
    };
    let mut seed = SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64) | 1;
    let empties = 64 - (root.black | root.white).count_ones();
    let solve = empties <= limits.endgame_empties;
    let max_depth = if solve { limits.max_depth.max(empties) } else { limits.max_depth };
    let mut best = moves[0];
    for depth in 1..=max_depth {
        s.can_abort = depth > 1;
        let (mut alpha, mut top, mut chosen) = (-INF, -INF, moves[0]);
        for &sq in &moves {
            let next = root.play(sq).expect("mossa legale");
            let window = if limits.noise > 0 { -INF } else { alpha };
            let score = -s.negamax(&next, depth - 1, -INF, -window);
            if s.aborted { return Some(best); }
            let noisy = score + if score.abs() >= WIN { 0 } else { random(&mut seed, limits.noise) };
            if (limits.noise > 0 || score > alpha) && noisy > top {
                top = noisy;
                chosen = sq;
            }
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
    rx: Receiver<Option<u8>>,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl Thinker {
    pub fn start(game: &Game, limits: Limits, wake: impl FnOnce() + Send + 'static) -> Thinker {
        let (tx, rx) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let root = *game.position();
        let handle = thread::spawn(move || {
            let _ = tx.send(search(&root, limits, &flag));
            wake();
        });
        Thinker { rx, stop, handle: Some(handle) }
    }

    /// `None` finché pensa.
    pub fn poll(&self) -> Option<Option<u8>> {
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

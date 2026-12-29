use crate::rules::{mask, neighbors};
use crate::{Color, Game, Move, Position, LINES};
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
}

const WIN: i32 = 30_000;
const INF: i32 = 32_000;

fn evaluate(p: &Position) -> i32 {
    let us = p.side_to_move();
    let score = |c: Color| {
        let (own, opp) = (p.pieces[c as usize], p.pieces[c.other() as usize]);
        let mut s = 100 * (p.on_board(c) as i32 + p.in_hand(c) as i32);
        for line in &LINES {
            let m = mask(line);
            match ((own & m).count_ones(), (opp & m).count_ones()) {
                (3, 0) => s += 18,
                (2, 0) => s += 10,
                _ => {}
            }
        }
        let empty = !(own | opp) & 0xff_ffff;
        s + 4 * (0..24).filter(|&i| own >> i & 1 != 0).map(|i| (neighbors(i) & empty).count_ones() as i32).sum::<i32>()
    };
    score(us) - score(us.other())
}

struct Searcher<'a> {
    stop: &'a AtomicBool,
    deadline: Instant,
    max_nodes: u64,
    nodes: u64,
    can_abort: bool,
    aborted: bool,
    path: Vec<u64>,
}

impl Searcher<'_> {
    fn negamax(&mut self, p: &Position, depth: i32, mut alpha: i32, beta: i32, ply: i32) -> i32 {
        self.nodes += 1;
        if self.can_abort && self.max_nodes > 0 && self.nodes > self.max_nodes { self.aborted = true; }
        if self.nodes % 256 == 0
            && (self.stop.load(Ordering::Relaxed) || (self.can_abort && Instant::now() >= self.deadline))
        {
            self.aborted = true;
        }
        if self.aborted { return 0; }
        let moves = p.legal_moves();
        if moves.is_empty() { return -WIN + ply; }
        let key = p.key();
        if p.quiet_plies() >= 100 || self.path.contains(&key) { return 0; }
        if depth <= 0 || ply >= 60 { return evaluate(p); }
        self.path.push(key);
        let mut best = -INF;
        let mut moves = moves;
        moves.sort_by_key(|m| m.remove.is_none());
        for &m in &moves {
            let score = -self.negamax(&p.make_move(m), depth - 1, -beta, -alpha, ply + 1);
            best = best.max(score);
            alpha = alpha.max(score);
            if alpha >= beta || self.aborted { break; }
        }
        self.path.pop();
        best
    }
}

fn random(seed: &mut u64, range: i32) -> i32 {
    if range == 0 { return 0; }
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    (*seed % (2 * range as u64 + 1)) as i32 - range
}

/// `history`: chiavi delle posizioni precedenti a `root`.
pub fn search(root: &Position, history: &[u64], limits: Limits, stop: &AtomicBool) -> Option<Move> {
    let mut moves = root.legal_moves();
    if moves.len() < 2 { return moves.pop(); }
    let mut s = Searcher {
        stop,
        deadline: Instant::now() + limits.time,
        max_nodes: limits.max_nodes,
        nodes: 0,
        can_abort: false,
        aborted: false,
        path: history.to_vec(),
    };
    let mut seed = SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64) | 1;
    moves.sort_by_key(|m| m.remove.is_none());
    let mut best = moves[0];
    for depth in 1..=limits.max_depth {
        s.can_abort = depth > 1;
        let (mut alpha, mut top, mut chosen) = (-INF, -INF, 0);
        for (i, m) in moves.iter().enumerate() {
            let window = if limits.noise > 0 { -INF } else { alpha };
            let score = -s.negamax(&root.make_move(*m), depth as i32 - 1, -INF, -window, 1);
            if s.aborted { return Some(best); }
            let noisy = score + if score.abs() > WIN - 100 { 0 } else { random(&mut seed, limits.noise) };
            // senza rumore, un punteggio <= alpha è solo un limite superiore
            if (limits.noise > 0 || score > alpha) && noisy > top { top = noisy; chosen = i; }
            alpha = alpha.max(score);
        }
        let m = moves.remove(chosen);
        best = m;
        moves.insert(0, m);
        if alpha.abs() > WIN - 100 || Instant::now() >= s.deadline || stop.load(Ordering::Relaxed) { break; }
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
    pub fn start(game: &Game, limits: Limits, wake: impl FnOnce() + Send + 'static) -> Thinker {
        let (tx, rx) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let root = *game.position();
        let mut history = game.keys();
        history.pop();
        let handle = thread::spawn(move || {
            let _ = tx.send(search(&root, &history, limits, &flag));
            wake();
        });
        Thinker { rx, stop, handle: Some(handle) }
    }

    /// `None` finché pensa; `Some(None)` se non c'è una mossa.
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

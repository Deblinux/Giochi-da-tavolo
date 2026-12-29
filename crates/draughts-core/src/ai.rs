use crate::{Color, Game, Move, Position};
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
    let mut score = 0;
    for sq in 0..64u8 {
        let Some(pc) = p.piece_at(sq) else { continue };
        let (f, r) = ((sq % 8) as i32, (sq / 8) as i32);
        let advance = if pc.color == Color::White { r } else { 7 - r };
        let value = if pc.king {
            300 + 4 * (f.min(7 - f) + r.min(7 - r))
        } else {
            // la prima riga fa da guardia contro le promozioni avversarie
            100 + 4 * advance + if advance == 0 { 10 } else { 0 } + f.min(7 - f)
        };
        score += if pc.color == p.side_to_move() { value } else { -value };
    }
    score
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
        if p.quiet_plies() >= 80 || self.path.contains(&key) { return 0; }
        // le prese sono obbligatorie: si prosegue finché la posizione non è tranquilla
        if (depth <= 0 && moves[0].captures.is_empty()) || ply >= 60 { return evaluate(p); }
        self.path.push(key);
        let mut best = -INF;
        for m in &moves {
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
    let mut best = moves[0].clone();
    for depth in 1..=limits.max_depth {
        s.can_abort = depth > 1;
        let (mut alpha, mut top, mut chosen) = (-INF, -INF, 0);
        for (i, m) in moves.iter().enumerate() {
            let window = if limits.noise > 0 { -INF } else { alpha };
            let score = -s.negamax(&root.make_move(m), depth as i32 - 1, -INF, -window, 1);
            if s.aborted { return Some(best); }
            let noisy = score + if score.abs() > WIN - 100 { 0 } else { random(&mut seed, limits.noise) };
            // senza rumore, un punteggio <= alpha è solo un limite superiore
            if (limits.noise > 0 || score > alpha) && noisy > top { top = noisy; chosen = i; }
            alpha = alpha.max(score);
        }
        let m = moves.remove(chosen);
        best = m.clone();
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

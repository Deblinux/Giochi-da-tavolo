use crate::rules::{has_four, H};
use crate::{Color, Game, Position, COLS, ROWS};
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

const WIN: i32 = 100_000;
const INF: i32 = 1_000_000;
/// Dal centro verso i bordi.
const ORDER: [usize; COLS] = [3, 2, 4, 1, 5, 0, 6];

/// Valore per chi ha il tratto: finestre di 4 ancora aperte e controllo del centro.
fn evaluate(p: &Position) -> i32 {
    let (own, opp) = match p.side_to_move() {
        Color::White => (p.white, p.black),
        Color::Black => (p.black, p.white),
    };
    let mut score = 0;
    for (dc, dr) in [(1i32, 0i32), (0, 1), (1, 1), (1, -1)] {
        for c in 0..COLS as i32 {
            for r in 0..ROWS as i32 {
                let (ec, er) = (c + 3 * dc, r + 3 * dr);
                if ec >= COLS as i32 || er < 0 || er >= ROWS as i32 { continue; }
                let window = (0..4).fold(0u64, |m, i| m | 1 << ((c + i * dc) as usize * H + (r + i * dr) as usize));
                let (a, b) = ((own & window).count_ones(), (opp & window).count_ones());
                let value = |n| [0, 1, 8, 50, 0][n as usize];
                if b == 0 { score += value(a); }
                if a == 0 { score -= value(b); }
            }
        }
    }
    let center = 0x3fu64 << (3 * H);
    score + 4 * ((own & center).count_ones() as i32 - (opp & center).count_ones() as i32)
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
        // ha appena mosso l'avversario: se ha fatto quattro, si è perso
        if has_four(p.white) || has_four(p.black) { return -WIN - depth as i32; }
        if p.is_full() { return 0; }
        if depth == 0 { return evaluate(p); }
        let mut best = -INF;
        for col in ORDER {
            let Some(next) = p.play(col) else { continue };
            let score = -self.negamax(&next, depth - 1, -beta, -alpha);
            best = best.max(score);
            alpha = alpha.max(score);
            if alpha >= beta || self.aborted { break; }
        }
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

/// Colonna scelta, `None` se la partita è finita.
pub fn search(root: &Position, limits: Limits, stop: &AtomicBool) -> Option<usize> {
    let mut moves: Vec<usize> = ORDER.into_iter().filter(|&c| root.play(c).is_some()).collect();
    let mut best = *moves.first()?;
    let mut s = Searcher {
        stop,
        deadline: Instant::now() + limits.time,
        max_nodes: limits.max_nodes,
        nodes: 0,
        can_abort: false,
        aborted: false,
    };
    let mut seed = SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64) | 1;
    let empties = (COLS * ROWS) as u32 - (root.white | root.black).count_ones();
    for depth in 1..=limits.max_depth.min(empties) {
        s.can_abort = depth > 1;
        let (mut alpha, mut top, mut chosen, mut exact) = (-INF, -INF, moves[0], -INF);
        for &col in &moves {
            let next = root.play(col).expect("mossa legale");
            let window = if limits.noise > 0 { -INF } else { alpha };
            let score = -s.negamax(&next, depth - 1, -INF, -window);
            if s.aborted { return Some(best); }
            let noisy = score + if score.abs() >= WIN { 0 } else { random(&mut seed, limits.noise) };
            if (limits.noise > 0 || score > alpha) && noisy > top {
                top = noisy;
                chosen = col;
                exact = score;
            }
            alpha = alpha.max(score);
        }
        best = chosen;
        moves.sort_by_key(|&m| m != best);
        if exact.abs() >= WIN || Instant::now() >= s.deadline || stop.load(Ordering::Relaxed) { break; }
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

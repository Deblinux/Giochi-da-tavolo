//! UCT con simulazioni casuali che non riempiono i propri occhi.
use crate::rules::{Color, Game, Move, Position, N};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

/// tetto di memoria dell'albero
const MAX_TREE: usize = 60_000;

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub playouts: u64,
    pub time: Duration,
    /// 0 = nessun tetto oltre a `playouts`
    pub max_nodes: u64,
}

struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

struct Node {
    pos: Position,
    mv: usize,
    visits: u32,
    /// vittorie di chi ha giocato `mv`
    wins: u32,
    children: Vec<usize>,
    untried: Vec<usize>,
}

fn candidates(p: &Position) -> Vec<usize> {
    let side = p.side_to_move();
    (0..N).filter(|&s| !p.is_eye(s, side) && p.apply(Move::Play(s)).is_some()).collect()
}

fn playout(mut p: Position, rng: &mut Rng) -> Color {
    for _ in 0..3 * N {
        if p.is_over() {
            break;
        }
        let side = p.side_to_move();
        let mut empty = [0; N];
        let mut len = 0;
        for s in (0..N).filter(|&s| p.stone(s).is_none()) {
            empty[len] = s;
            len += 1;
        }
        let mut chosen = None;
        while len > 0 && chosen.is_none() {
            let i = rng.below(len);
            let s = empty[i];
            if !p.is_eye(s, side) {
                chosen = p.apply(Move::Play(s));
            }
            len -= 1;
            empty[i] = empty[len];
        }
        match chosen.or_else(|| p.apply(Move::Pass)) {
            Some(next) => p = next,
            None => break,
        }
    }
    p.leader()
}

pub fn choose(game: &Game, limits: Limits, stop: &AtomicBool, seed: u64) -> Option<Move> {
    let root = *game.position();
    if root.is_over() {
        return None;
    }
    // l'avversario ha passato e il punteggio basta: si chiude la partita
    if root.passes() == 1 && root.leader() == root.side_to_move() {
        return Some(Move::Pass);
    }
    let mut moves = candidates(&root);
    moves.retain(|&s| game.try_move(Move::Play(s)).is_some());
    if moves.is_empty() {
        return Some(Move::Pass);
    }
    let mut rng = Rng(seed | 1);
    let budget = if limits.max_nodes > 0 { limits.playouts.min(limits.max_nodes) } else { limits.playouts };
    let deadline = Instant::now() + limits.time;
    let mut tree = vec![Node { pos: root, mv: 0, visits: 0, wins: 0, children: Vec::new(), untried: moves }];
    for _ in 0..budget.max(1) {
        if stop.load(Ordering::Relaxed) || Instant::now() >= deadline {
            break;
        }
        let mut path = vec![0];
        let mut at = 0;
        while tree[at].untried.is_empty() && !tree[at].children.is_empty() {
            let log = f64::from(tree[at].visits.max(1)).ln();
            let score = |&i: &usize| {
                let n = f64::from(tree[i].visits.max(1));
                f64::from(tree[i].wins) / n + 0.7 * (log / n).sqrt()
            };
            let Some(&best) = tree[at].children.iter().max_by(|a, b| score(a).total_cmp(&score(b))) else { break };
            at = best;
            path.push(at);
        }
        if !tree[at].untried.is_empty() && tree.len() < MAX_TREE {
            let i = rng.below(tree[at].untried.len());
            let mv = tree[at].untried.swap_remove(i);
            if let Some(pos) = tree[at].pos.apply(Move::Play(mv)) {
                let child = tree.len();
                tree.push(Node { pos, mv, visits: 0, wins: 0, children: Vec::new(), untried: candidates(&pos) });
                tree[at].children.push(child);
                at = child;
                path.push(at);
            }
        }
        let winner = playout(tree[at].pos, &mut rng);
        for i in path {
            tree[i].visits += 1;
            tree[i].wins += u32::from(winner != tree[i].pos.side_to_move());
        }
    }
    let best = tree[0].children.iter().max_by_key(|&&i| tree[i].visits);
    // interrotto prima della prima simulazione: una mossa legale qualsiasi
    Some(Move::Play(best.map_or_else(|| tree[0].untried[0], |&i| tree[i].mv)))
}

pub struct Thinker {
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<Option<Move>>>,
}

impl Thinker {
    pub fn start(game: &Game, limits: Limits, on_done: impl FnOnce() + Send + 'static) -> Thinker {
        let game = game.clone();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(1, |d| d.as_nanos() as u64);
        let handle = thread::spawn(move || {
            let mv = choose(&game, limits, &flag, seed);
            on_done();
            mv
        });
        Thinker { stop, handle: Some(handle) }
    }

    /// `None` finché il motore lavora.
    pub fn take(&mut self) -> Option<Option<Move>> {
        if !self.handle.as_ref()?.is_finished() {
            return None;
        }
        Some(self.handle.take()?.join().ok().flatten())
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

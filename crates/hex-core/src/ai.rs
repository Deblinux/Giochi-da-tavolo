//! UCT + RAVE: ogni simulazione riempie il tavoliere (nell'Hex c'è sempre un vincitore).
use crate::rules::{connected, Color, Move, Position, N, SIZE};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

/// tetto di memoria dell'albero
const MAX_TREE: usize = 250_000;

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub playouts: u64,
    pub time: Duration,
    /// 0 = nessun tetto oltre a `playouts`
    pub max_nodes: u64,
    /// blocca le vittorie in una mossa e valuta lo scambio
    pub tactics: bool,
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

#[derive(Default)]
struct Node {
    mv: usize,
    visits: f32,
    wins: f32,
    rave_visits: f32,
    rave_wins: f32,
    /// figli contigui nell'arena
    first: usize,
    count: usize,
}

impl Node {
    fn value(&self, log: f32) -> f32 {
        const K: f32 = 300.0;
        let q = if self.visits > 0.0 { self.wins / self.visits } else { 0.5 };
        let rave = if self.rave_visits > 0.0 { self.rave_wins / self.rave_visits } else { 0.6 };
        let beta = (K / (3.0 * self.visits + K)).sqrt();
        (1.0 - beta) * q + beta * rave + 0.1 * (log / (self.visits + 1.0)).sqrt()
    }
}

/// Casella che dà subito la vittoria a `color`.
fn winning_cell(p: &Position, color: Color) -> Option<usize> {
    let mut cells = *p.cells();
    (0..N).find(|&s| {
        if cells[s].is_some() {
            return false;
        }
        cells[s] = Some(color);
        let won = connected(&cells, color);
        cells[s] = None;
        won
    })
}

fn search(root: &Position, limits: Limits, stop: &AtomicBool, rng: &mut Rng) -> Option<usize> {
    let budget = if limits.max_nodes > 0 { limits.playouts.min(limits.max_nodes) } else { limits.playouts };
    let deadline = Instant::now() + limits.time;
    let mut tree = vec![Node::default()];
    for _ in 0..budget.max(1) {
        if stop.load(Ordering::Relaxed) || Instant::now() >= deadline {
            break;
        }
        let mut cells = *root.cells();
        let mut side = root.side_to_move();
        let mut path = vec![0];
        let mut at = 0;
        loop {
            // espansione alla radice e nei nodi già visitati abbastanza
            if tree[at].count == 0 && (at == 0 || tree[at].visits >= 8.0) && tree.len() + N < MAX_TREE {
                let first = tree.len();
                tree.extend((0..N).filter(|&s| cells[s].is_none()).map(|mv| Node { mv, ..Node::default() }));
                tree[at].first = first;
                tree[at].count = tree.len() - first;
            }
            let Node { first, count, visits, .. } = tree[at];
            let log = visits.max(1.0).ln();
            let Some(best) = (first..first + count).max_by(|&a, &b| tree[a].value(log).total_cmp(&tree[b].value(log)))
            else {
                break;
            };
            at = best;
            cells[tree[at].mv] = Some(side);
            side = side.opposite();
            path.push(at);
            if tree[at].visits == 0.0 {
                break;
            }
        }
        let mut empty = [0; N];
        let mut len = 0;
        for s in (0..N).filter(|&s| cells[s].is_none()) {
            empty[len] = s;
            len += 1;
        }
        while len > 0 {
            let i = rng.below(len);
            cells[empty[i]] = Some(side);
            side = side.opposite();
            len -= 1;
            empty[i] = empty[len];
        }
        let winner = if connected(&cells, Color::Black) { Color::Black } else { Color::White };
        let mut mover = root.side_to_move();
        for &i in &path {
            let won = f32::from(u8::from(winner == mover));
            // AMAF: le mosse di `mover` comparse più avanti valgono anche qui
            let Node { first, count, .. } = tree[i];
            for child in &mut tree[first..first + count] {
                if cells[child.mv] == Some(mover) {
                    child.rave_visits += 1.0;
                    child.rave_wins += won;
                }
            }
            // il valore del nodo è quello di chi ci è arrivato
            tree[i].visits += 1.0;
            tree[i].wins += 1.0 - won;
            mover = mover.opposite();
        }
    }
    let Node { first, count, .. } = tree[0];
    (first..first + count).max_by(|&a, &b| tree[a].visits.total_cmp(&tree[b].visits)).map(|i| tree[i].mv)
}

pub fn choose(root: &Position, limits: Limits, stop: &AtomicBool, seed: u64) -> Option<Move> {
    if root.winner().is_some() {
        return None;
    }
    let side = root.side_to_move();
    if let Some(s) = winning_cell(root, side) {
        return Some(Move::Play(s));
    }
    if limits.tactics {
        // un'apertura vicina al centro è troppo forte per lasciarla
        if let Some(first) = root.last_move().filter(|_| root.can_swap()) {
            let middle = 2..SIZE - 2;
            if middle.contains(&(first / SIZE)) && middle.contains(&(first % SIZE)) {
                return Some(Move::Swap);
            }
        }
        if let Some(s) = winning_cell(root, side.opposite()) {
            return Some(Move::Play(s));
        }
    }
    let mut rng = Rng(seed | 1);
    search(root, limits, stop, &mut rng)
        .or_else(|| (0..N).find(|&s| root.stone(s).is_none()))
        .map(Move::Play)
}

pub struct Thinker {
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<Option<Move>>>,
}

impl Thinker {
    pub fn start(root: &Position, limits: Limits, on_done: impl FnOnce() + Send + 'static) -> Thinker {
        let root = *root;
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(1, |d| d.as_nanos() as u64);
        let handle = thread::spawn(move || {
            let mv = choose(&root, limits, &flag, seed);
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

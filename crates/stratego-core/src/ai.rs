//! Il motore non bara: i gradi nascosti vengono estratti a sorte tra quelli ancora
//! possibili, e ogni mondo ipotetico è esplorato con alfa-beta.
use crate::rules::{preset, Color, Move, Position, Rank, Step, SIZE};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub depth: u8,
    pub samples: u8,
    pub time: Duration,
    /// 0 = senza tetto
    pub max_nodes: u64,
}

struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n.max(1) as u64) as usize
    }
}

/// Valori per Flag..Bomb.
const VALUE: [i32; 12] = [10_000, 120, 30, 90, 40, 60, 90, 140, 220, 320, 420, 70];
const WIN: i32 = 1_000_000;

fn evaluate(p: &Position, me: Color) -> i32 {
    if let Some(winner) = p.winner() {
        return winner.map_or(0, |c| if c == me { WIN } else { -WIN });
    }
    let mut score = 0;
    for sq in 0..SIZE * SIZE {
        let Some(q) = p.piece(sq) else { continue };
        let row = (sq / SIZE) as i32;
        let advance = if q.color == Color::White { 9 - row } else { row };
        let mut v = VALUE[q.rank as usize];
        if q.rank.movable() {
            v += advance * 3;
        }
        if q.revealed {
            v -= VALUE[q.rank as usize] / 8;
        }
        score += if q.color == me { v } else { -v };
    }
    score
}

/// Mondo ipotetico coerente con ciò che `me` sa.
fn determinize(p: &Position, me: Color, rng: &mut Rng) -> Position {
    let mut world = *p;
    let hidden: Vec<usize> = (0..SIZE * SIZE)
        .filter(|&sq| p.board[sq].is_some_and(|q| q.color != me && !q.revealed))
        .collect();
    let mut pool: Vec<Rank> = hidden.iter().filter_map(|&sq| p.board[sq].map(|q| q.rank)).collect();
    for i in (1..pool.len()).rev() {
        pool.swap(i, rng.below(i + 1));
    }
    // prima i pezzi già mossi: non possono essere bombe o bandiera
    let mut order = hidden;
    order.sort_by_key(|&sq| !p.board[sq].is_some_and(|q| q.moved));
    for sq in order {
        if let Some(q) = world.board[sq].as_mut() {
            let i = pool.iter().position(|r| !q.moved || r.movable()).unwrap_or(0);
            q.rank = pool.swap_remove(i);
        }
    }
    world
}

struct Search<'a> {
    stop: &'a AtomicBool,
    deadline: Instant,
    nodes: u64,
    max_nodes: u64,
}

impl Search<'_> {
    fn out(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
            || (self.max_nodes > 0 && self.nodes >= self.max_nodes)
            || Instant::now() >= self.deadline
    }

    /// Negamax alfa-beta, catture per prime.
    fn run(&mut self, p: &Position, depth: u8, mut alpha: i32, beta: i32) -> i32 {
        self.nodes += 1;
        if depth == 0 || p.winner().is_some() || self.out() {
            return evaluate(p, p.side_to_move());
        }
        let mut steps = p.steps();
        steps.sort_by_key(|s| p.piece(s.to).is_none());
        let mut best = -2 * WIN;
        for s in steps {
            let Some(next) = p.apply(Move::Step(s)) else { continue };
            best = best.max(-self.run(&next, depth - 1, -beta, -alpha));
            alpha = alpha.max(best);
            if alpha >= beta {
                break;
            }
        }
        best
    }
}

pub fn choose(p: &Position, limits: Limits, stop: &AtomicBool, seed: u64) -> Option<Move> {
    let mut rng = Rng(seed | 1);
    if p.winner().is_some() {
        return None;
    }
    if p.deploying() {
        // uno dei preset, a volte specchiato
        let mut setup = preset(rng.below(3));
        if rng.below(2) == 1 {
            setup.chunks_mut(SIZE).for_each(<[Rank]>::reverse);
        }
        return Some(Move::Deploy(setup));
    }
    let me = p.side_to_move();
    let steps = p.steps();
    if steps.is_empty() {
        return None;
    }
    let mut search = Search { stop, deadline: Instant::now() + limits.time, nodes: 0, max_nodes: limits.max_nodes };
    let mut totals = vec![0i64; steps.len()];
    for sample in 0..limits.samples.max(1) {
        let world = determinize(p, me, &mut rng);
        let mut round = vec![0i64; steps.len()];
        for (i, &s) in steps.iter().enumerate() {
            let Some(next) = world.apply(Move::Step(s)) else { continue };
            round[i] = i64::from(-search.run(&next, limits.depth.saturating_sub(1), -2 * WIN, 2 * WIN));
        }
        // un giro incompleto falserebbe il confronto (il primo vale comunque)
        if search.out() && sample > 0 {
            break;
        }
        totals.iter_mut().zip(round).for_each(|(t, r)| *t += r);
        if search.out() {
            break;
        }
    }
    // piccolo rumore per non ripetere sempre le stesse mosse
    let best = (0..steps.len()).max_by_key(|&i| totals[i] * 16 + rng.below(16 * usize::from(limits.samples.max(1)) * 4) as i64)?;
    let chosen: Step = steps[best];
    Some(Move::Step(chosen))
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
            let m = choose(&root, limits, &flag, seed);
            on_done();
            m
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

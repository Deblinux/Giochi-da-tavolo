//! Euristica (dimensione, angoli propri e tolti) con risposta avversaria al livello alto.
use crate::pieces::orientations;
use crate::rules::{Color, Move, Position, SIZE};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// 1 = scelta rapida, 2 = angoli, 3 = anche la risposta avversaria
    pub level: u8,
    pub time: Duration,
    /// mosse valutate; 0 = senza tetto
    pub max_nodes: u64,
}

struct Budget<'a> {
    stop: &'a AtomicBool,
    deadline: Instant,
    left: u64,
}

impl Budget<'_> {
    fn spend(&mut self) -> bool {
        if self.left == 0 || self.stop.load(Ordering::Relaxed) || Instant::now() >= self.deadline {
            return false;
        }
        self.left -= 1;
        true
    }
}

fn quick(m: Move) -> i32 {
    let cells = orientations(m.piece)[m.orient].cells.len() as i32;
    let center: i32 = m.cells().map(|(x, y)| 13 - (2 * x as i32 - 13).abs().max((2 * y as i32 - 13).abs())).sum();
    cells * 100 + center
}

fn value(pos: &Position, m: Move) -> i32 {
    let me = pos.side_to_move();
    let Some(next) = pos.apply(m) else { return i32::MIN };
    quick(m) + 14 * next.anchor_count(me) - 18 * next.anchor_count(me.opposite())
}

pub fn choose(pos: &Position, limits: Limits, stop: &AtomicBool, seed: u64) -> Option<Move> {
    let mut moves = pos.legal_moves();
    if moves.is_empty() {
        return None;
    }
    // ordine per euristica rapida: anche se il tempo finisce la mossa è sensata
    let jitter = if limits.level <= 1 { 250 } else { 6 };
    moves.sort_by_cached_key(|m| {
        let noise = (seed ^ (m.piece * 977 + m.orient * 131 + m.x * SIZE + m.y) as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 40;
        -(quick(*m) + (noise % jitter) as i32)
    });
    if limits.level <= 1 {
        return Some(moves[0]);
    }
    let left = if limits.max_nodes == 0 { u64::MAX } else { limits.max_nodes };
    let mut budget = Budget { stop, deadline: Instant::now() + limits.time, left };
    let mut scored = Vec::new();
    for &m in &moves {
        if !budget.spend() {
            break;
        }
        scored.push((value(pos, m), m));
    }
    scored.sort_by_key(|&(v, _)| -v);
    let mut best = scored.first().map(|&(v, m)| (v, m));
    if limits.level >= 3 {
        let me: Color = pos.side_to_move();
        let mut deep: Option<(i32, Move)> = None;
        for &(v, m) in scored.iter().take(12) {
            let Some(next) = pos.apply(m) else { continue };
            let mut reply = 0;
            let mut complete = true;
            if next.side_to_move() != me {
                let mut replies = next.legal_moves();
                replies.sort_by_cached_key(|&r| -quick(r));
                for r in replies.into_iter().take(60) {
                    if !budget.spend() {
                        complete = false;
                        break;
                    }
                    reply = reply.max(value(&next, r));
                }
            }
            if !complete {
                break;
            }
            if deep.is_none_or(|(b, _)| v - reply / 2 > b) {
                deep = Some((v - reply / 2, m));
            }
        }
        best = deep.or(best);
    }
    Some(best.map_or(moves[0], |(_, m)| m))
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

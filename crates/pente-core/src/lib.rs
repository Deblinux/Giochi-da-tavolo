use std::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

pub const SIZE: usize = 19;
pub const WIN_PAIRS: u8 = 5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Color {
    White,
    Black,
}

impl Color {
    pub fn opposite(self) -> Self {
        match self {
            Color::White => Color::Black,
            Color::Black => Color::White,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Win(Color),
    Draw,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Position {
    pub board: [Option<Color>; SIZE * SIZE],
    pub turn: Color,
    pub captures_white: u8,
    pub captures_black: u8,
    pub last_move: Option<usize>,
}

impl Default for Position {
    fn default() -> Self {
        Self {
            board: [None; SIZE * SIZE],
            turn: Color::Black,
            captures_white: 0,
            captures_black: 0,
            last_move: None,
        }
    }
}

impl Position {
    const DIRS: [(isize, isize); 4] = [(1, 0), (0, 1), (1, 1), (1, -1)];

    pub fn captures(&self, c: Color) -> u8 {
        if c == Color::White { self.captures_white } else { self.captures_black }
    }

    fn has_five(&self, c: Color) -> bool {
        for r in 0..SIZE {
            for col in 0..SIZE {
                if self.board[r * SIZE + col] != Some(c) {
                    continue;
                }
                for (dr, dc) in Self::DIRS {
                    let mut ok = true;
                    for k in 1..5 {
                        let nr = r as isize + dr * k;
                        let nc = col as isize + dc * k;
                        if nr < 0 || nc < 0 || nr >= SIZE as isize || nc >= SIZE as isize {
                            ok = false;
                            break;
                        }
                        if self.board[nr as usize * SIZE + nc as usize] != Some(c) {
                            ok = false;
                            break;
                        }
                    }
                    if ok {
                        return true;
                    }
                }
            }
        }
        false
    }

    pub fn outcome(&self) -> Option<Outcome> {
        if self.captures_white >= WIN_PAIRS || self.has_five(Color::White) {
            Some(Outcome::Win(Color::White))
        } else if self.captures_black >= WIN_PAIRS || self.has_five(Color::Black) {
            Some(Outcome::Win(Color::Black))
        } else if self.board.iter().all(|c| c.is_some()) {
            Some(Outcome::Draw)
        } else {
            None
        }
    }

    pub fn apply_move(&self, idx: usize) -> Option<Self> {
        if idx >= SIZE * SIZE || self.outcome().is_some() || self.board[idx].is_some() {
            return None;
        }
        let mut next = *self;
        let c = self.turn;
        let opp = c.opposite();
        next.board[idx] = Some(c);

        let r = (idx / SIZE) as isize;
        let col = (idx % SIZE) as isize;
        let mut gained: u8 = 0;

        for (dr, dc) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1), (1, -1), (-1, 1)] {
            let r1 = r + dr;
            let c1 = col + dc;
            let r2 = r + dr * 2;
            let c2 = col + dc * 2;
            let r3 = r + dr * 3;
            let c3 = col + dc * 3;
            if [r1, r2, r3].iter().any(|&v| v < 0 || v >= SIZE as isize)
                || [c1, c2, c3].iter().any(|&v| v < 0 || v >= SIZE as isize)
            {
                continue;
            }
            let i1 = r1 as usize * SIZE + c1 as usize;
            let i2 = r2 as usize * SIZE + c2 as usize;
            let i3 = r3 as usize * SIZE + c3 as usize;
            if next.board[i1] == Some(opp) && next.board[i2] == Some(opp) && next.board[i3] == Some(c) {
                next.board[i1] = None;
                next.board[i2] = None;
                gained += 1;
            }
        }

        if c == Color::White {
            next.captures_white = next.captures_white.saturating_add(gained);
        } else {
            next.captures_black = next.captures_black.saturating_add(gained);
        }
        next.last_move = Some(idx);
        next.turn = opp;
        Some(next)
    }

    pub fn candidate_moves(&self) -> Vec<usize> {
        if self.outcome().is_some() {
            return Vec::new();
        }
        let center = (SIZE / 2) * SIZE + (SIZE / 2);
        if self.last_move.is_none() {
            return vec![center];
        }
        let mut out = Vec::new();
        for idx in 0..(SIZE * SIZE) {
            if self.board[idx].is_some() {
                continue;
            }
            let r = (idx / SIZE) as isize;
            let c = (idx % SIZE) as isize;
            let near = (-2..=2).any(|dr| {
                (-2..=2).any(|dc| {
                    let nr = r + dr;
                    let nc = c + dc;
                    nr >= 0
                        && nc >= 0
                        && nr < SIZE as isize
                        && nc < SIZE as isize
                        && self.board[nr as usize * SIZE + nc as usize].is_some()
                })
            });
            if near {
                out.push(idx);
            }
        }
        if out.is_empty() {
            out.push(center);
        }
        out
    }

    pub fn evaluate(&self, perspective: Color) -> i32 {
        let opp = perspective.opposite();
        (self.captures(perspective) as i32 - self.captures(opp) as i32) * 120
    }
}

#[derive(Clone, Debug)]
pub struct Game {
    history_pos: Vec<Position>,
    notation: Vec<String>,
    cursor: usize,
}

impl Default for Game {
    fn default() -> Self {
        Self {
            history_pos: vec![Position::default()],
            notation: Vec::new(),
            cursor: 0,
        }
    }
}

impl Game {
    pub fn position(&self) -> &Position { &self.history_pos[self.cursor] }
    pub fn outcome(&self) -> Option<Outcome> { self.position().outcome() }
    pub fn history(&self) -> &[String] { &self.notation }
    pub fn cursor(&self) -> usize { self.cursor }

    pub fn goto(&mut self, ply: usize) {
        if ply < self.history_pos.len() {
            self.cursor = ply;
        }
    }

    pub fn play_move(&mut self, idx: usize) -> bool {
        let prev = *self.position();
        let Some(next) = prev.apply_move(idx) else { return false };
        self.history_pos.truncate(self.cursor + 1);
        self.notation.truncate(self.cursor);
        let side_ch = if prev.turn == Color::Black { "N" } else { "B" };
        let col_ch = (b'A' + (idx % SIZE) as u8) as char;
        let row_n = idx / SIZE + 1;
        self.notation.push(format!("{side_ch} {col_ch}{row_n}"));
        self.history_pos.push(next);
        self.cursor += 1;
        true
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub time: Duration,
    pub max_nodes: u64,
}

fn pick_move(root: &Position, limits: Limits, stop: Arc<AtomicBool>) -> Option<usize> {
    let moves = root.candidate_moves();
    if moves.is_empty() { return None; }
    let color = root.turn;
    let deadline = Instant::now() + limits.time.max(Duration::from_millis(10));
    let mut best = moves[0];
    let mut best_score = i32::MIN;
    let mut nodes = 0u64;

    for m in moves {
        if stop.load(AtomicOrdering::Relaxed) || Instant::now() >= deadline { break; }
        if limits.max_nodes > 0 && nodes >= limits.max_nodes { break; }
        nodes += 1;
        let Some(next) = root.apply_move(m) else { continue };
        let mut s = next.evaluate(color);
        if next.outcome() == Some(Outcome::Win(color)) {
            s += 100_000;
        }
        if s > best_score {
            best_score = s;
            best = m;
        }
    }
    Some(best)
}

pub struct Thinker {
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<Option<usize>>>,
}

impl Thinker {
    pub fn start<F>(root: &Position, limits: Limits, on_done: F) -> Self
    where
        F: FnOnce() + Send + 'static,
    {
        let root = *root;
        let stop = Arc::new(AtomicBool::new(false));
        let stop_t = stop.clone();
        let handle = thread::spawn(move || {
            let res = pick_move(&root, limits, stop_t);
            on_done();
            res
        });
        Self { stop, handle: Some(handle) }
    }

    pub fn take(&mut self) -> Option<Option<usize>> {
        let h = self.handle.as_ref()?;
        if !h.is_finished() { return None; }
        self.handle.take()?.join().ok()
    }
}

impl Drop for Thinker {
    fn drop(&mut self) {
        self.stop.store(true, AtomicOrdering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

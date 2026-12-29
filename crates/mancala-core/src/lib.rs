use std::cmp::Ordering;
use std::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

pub const PITS: usize = 6;
pub const INITIAL_SEEDS: u8 = 4;
pub const WHITE_STORE: usize = 6;
pub const BLACK_STORE: usize = 13;
pub const SLOTS: usize = 14; // 0..6 Bianco, 6 magazzino Bianco, 7..13 Nero, 13 magazzino Nero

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

    pub fn store(self) -> usize {
        match self {
            Color::White => WHITE_STORE,
            Color::Black => BLACK_STORE,
        }
    }

    pub fn own_pits(self) -> std::ops::Range<usize> {
        match self {
            Color::White => 0..PITS,
            Color::Black => (PITS + 1)..BLACK_STORE,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Win(Color),
    Draw,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Move {
    /// Indice assoluto della buca (0..6 per Bianco, 7..13 per Nero).
    pub pit: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Position {
    board: [u8; SLOTS],
    turn: Color,
    last_move: Option<Move>,
}

impl Default for Position {
    fn default() -> Self {
        let mut board = [0u8; SLOTS];
        for i in Color::White.own_pits() {
            board[i] = INITIAL_SEEDS;
        }
        for i in Color::Black.own_pits() {
            board[i] = INITIAL_SEEDS;
        }
        Self {
            board,
            turn: Color::White,
            last_move: None,
        }
    }
}

fn opposite_pit(pit: usize) -> Option<usize> {
    if pit < PITS {
        Some(BLACK_STORE - 1 - pit)
    } else if ((PITS + 1)..BLACK_STORE).contains(&pit) {
        Some(BLACK_STORE - 1 - pit)
    } else {
        None
    }
}

impl Position {
    pub fn turn(&self) -> Color {
        self.turn
    }

    pub fn seeds_at(&self, slot: usize) -> u8 {
        self.board.get(slot).copied().unwrap_or(0)
    }

    pub fn store(&self, color: Color) -> u8 {
        self.board[color.store()]
    }

    pub fn last_move(&self) -> Option<Move> {
        self.last_move
    }

    pub fn is_own_pit(&self, slot: usize) -> bool {
        self.turn.own_pits().contains(&slot)
    }

    pub fn legal_moves(&self) -> Vec<Move> {
        if self.outcome().is_some() {
            return Vec::new();
        }
        self.turn
            .own_pits()
            .filter(|&pit| self.board[pit] > 0)
            .map(|pit| Move { pit })
            .collect()
    }

    pub fn is_legal(&self, m: Move) -> bool {
        self.is_own_pit(m.pit) && self.board[m.pit] > 0 && self.outcome().is_none()
    }

    fn sides_empty(&self) -> bool {
        let w_empty = Color::White.own_pits().all(|i| self.board[i] == 0);
        let b_empty = Color::Black.own_pits().all(|i| self.board[i] == 0);
        w_empty || b_empty
    }

    fn sweep_remaining(&mut self) {
        let mut w_rem = 0u8;
        for i in Color::White.own_pits() {
            w_rem += self.board[i];
            self.board[i] = 0;
        }
        self.board[WHITE_STORE] += w_rem;

        let mut b_rem = 0u8;
        for i in Color::Black.own_pits() {
            b_rem += self.board[i];
            self.board[i] = 0;
        }
        self.board[BLACK_STORE] += b_rem;
    }

    pub fn apply(&self, m: Move) -> Option<(Self, bool)> {
        if !self.is_legal(m) {
            return None;
        }
        let mut next = *self;
        let player = self.turn;
        let opp_store = player.opposite().store();
        let own_store = player.store();

        let mut seeds = next.board[m.pit];
        next.board[m.pit] = 0;
        let mut slot = m.pit;

        while seeds > 0 {
            slot = (slot + 1) % SLOTS;
            if slot == opp_store {
                continue;
            }
            next.board[slot] += 1;
            seeds -= 1;
        }

        // Cattura: ultimo seme in una buca vuota del proprio lato
        if player.own_pits().contains(&slot) && next.board[slot] == 1 {
            if let Some(opp) = opposite_pit(slot) {
                if next.board[opp] > 0 {
                    next.board[own_store] += next.board[opp] + next.board[slot];
                    next.board[opp] = 0;
                    next.board[slot] = 0;
                }
            }
        }

        let extra_turn = slot == own_store;

        if next.sides_empty() {
            next.sweep_remaining();
            next.turn = player.opposite();
        } else if !extra_turn {
            next.turn = player.opposite();
        }

        next.last_move = Some(m);
        Some((next, extra_turn))
    }

    pub fn outcome(&self) -> Option<Outcome> {
        if !self.sides_empty() {
            return None;
        }
        let w = self.board[WHITE_STORE];
        let b = self.board[BLACK_STORE];
        match w.cmp(&b) {
            Ordering::Greater => Some(Outcome::Win(Color::White)),
            Ordering::Less => Some(Outcome::Win(Color::Black)),
            Ordering::Equal => Some(Outcome::Draw),
        }
    }

    pub fn evaluate(&self, perspective: Color) -> i32 {
        let own_store = self.board[perspective.store()] as i32;
        let opp_store = self.board[perspective.opposite().store()] as i32;
        let own_pits: i32 = perspective.own_pits().map(|i| self.board[i] as i32).sum();
        let opp_pits: i32 = perspective.opposite().own_pits().map(|i| self.board[i] as i32).sum();
        (own_store - opp_store) * 10 + (own_pits - opp_pits)
    }
}

#[derive(Clone, Debug)]
pub struct Game {
    history_pos: Vec<Position>,
    notation: Vec<String>,
    extra_turns: Vec<bool>,
    cursor: usize,
}

impl Default for Game {
    fn default() -> Self {
        Self {
            history_pos: vec![Position::default()],
            notation: Vec::new(),
            extra_turns: Vec::new(),
            cursor: 0,
        }
    }
}

impl Game {
    pub fn position(&self) -> &Position {
        &self.history_pos[self.cursor]
    }

    pub fn outcome(&self) -> Option<Outcome> {
        self.position().outcome()
    }

    pub fn history(&self) -> &[String] {
        &self.notation
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn last_was_extra_turn(&self) -> bool {
        self.cursor > 0 && self.extra_turns[self.cursor - 1]
    }

    pub fn goto(&mut self, ply: usize) {
        if ply < self.history_pos.len() {
            self.cursor = ply;
        }
    }

    pub fn play(&mut self, m: Move) -> bool {
        let Some((next, extra)) = self.position().apply(m) else {
            return false;
        };
        self.history_pos.truncate(self.cursor + 1);
        self.notation.truncate(self.cursor);
        self.extra_turns.truncate(self.cursor);

        let label = match self.position().turn() {
            Color::White => format!("B{}", m.pit + 1),
            Color::Black => format!("N{}", m.pit - PITS),
        };
        self.history_pos.push(next);
        self.notation.push(label);
        self.extra_turns.push(extra);
        self.cursor += 1;
        true
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub max_depth: u8,
    pub time: Duration,
    pub max_nodes: u64,
    pub noise: i32,
}

struct SearchState {
    nodes: u64,
    deadline: Instant,
    max_nodes: u64,
    stop: Arc<AtomicBool>,
}

impl SearchState {
    fn aborted(&mut self) -> bool {
        if self.stop.load(AtomicOrdering::Relaxed) {
            return true;
        }
        self.nodes += 1;
        if self.max_nodes > 0 && self.nodes >= self.max_nodes {
            return true;
        }
        (self.nodes & 0x3F) == 0 && Instant::now() >= self.deadline
    }
}

fn alphabeta(
    pos: &Position,
    depth: u8,
    mut alpha: i32,
    mut beta: i32,
    root_color: Color,
    state: &mut SearchState,
) -> i32 {
    if state.aborted() {
        return pos.evaluate(root_color);
    }
    if let Some(outcome) = pos.outcome() {
        return match outcome {
            Outcome::Win(c) if c == root_color => 10_000 + depth as i32,
            Outcome::Win(_) => -10_000 - depth as i32,
            Outcome::Draw => 0,
        };
    }
    if depth == 0 {
        return pos.evaluate(root_color);
    }

    let moves = pos.legal_moves();
    if moves.is_empty() {
        return pos.evaluate(root_color);
    }

    let maximizing = pos.turn() == root_color;
    let mut best = if maximizing { i32::MIN + 1 } else { i32::MAX - 1 };

    for m in moves {
        let Some((next, extra)) = pos.apply(m) else {
            continue;
        };
        let next_depth = if extra { depth } else { depth.saturating_sub(1) };
        let score = alphabeta(&next, next_depth, alpha, beta, root_color, state);
        if maximizing {
            best = best.max(score);
            alpha = alpha.max(best);
        } else {
            best = best.min(score);
            beta = beta.min(best);
        }
        if alpha >= beta || state.aborted() {
            break;
        }
    }
    best
}

fn pick_move(root: &Position, limits: Limits, stop: Arc<AtomicBool>) -> Option<Move> {
    let moves = root.legal_moves();
    if moves.is_empty() {
        return None;
    }
    if moves.len() == 1 {
        return Some(moves[0]);
    }

    let root_color = root.turn();
    let deadline = Instant::now() + limits.time.max(Duration::from_millis(10));
    let mut best_move = moves[0];

    for depth in 1..=limits.max_depth.max(1) {
        if stop.load(AtomicOrdering::Relaxed) || Instant::now() >= deadline {
            break;
        }
        let mut state = SearchState {
            nodes: 0,
            deadline,
            max_nodes: limits.max_nodes,
            stop: stop.clone(),
        };
        let mut candidates: Vec<(Move, i32)> = Vec::with_capacity(moves.len());
        let mut alpha = i32::MIN + 1;
        let beta = i32::MAX - 1;

        for &m in &moves {
            let Some((next, extra)) = root.apply(m) else {
                continue;
            };
            let next_depth = if extra { depth } else { depth.saturating_sub(1) };
            let mut score = alphabeta(&next, next_depth, alpha, beta, root_color, &mut state);
            if limits.noise > 0 {
                let jitter = ((m.pit as i32 * 37 + depth as i32 * 13) % (limits.noise * 2 + 1)) - limits.noise;
                score += jitter;
            }
            candidates.push((m, score));
            alpha = alpha.max(score);
            if state.aborted() {
                break;
            }
        }

        if let Some(&(m, _)) = candidates.iter().max_by_key(|(_, s)| *s) {
            best_move = m;
        }
    }

    Some(best_move)
}

pub struct Thinker {
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<Option<Move>>>,
}

impl Thinker {
    pub fn start<F>(root: &Position, limits: Limits, on_done: F) -> Self
    where
        F: FnOnce() + Send + 'static,
    {
        let root = *root;
        let stop = Arc::new(AtomicBool::new(false));
        let stop_thread = stop.clone();
        let handle = thread::spawn(move || {
            let res = pick_move(&root, limits, stop_thread);
            on_done();
            res
        });
        Self {
            stop,
            handle: Some(handle),
        }
    }

    pub fn poll(&self) -> Option<Option<Move>> {
        let handle = self.handle.as_ref()?;
        if !handle.is_finished() {
            return None;
        }
        None
    }

    pub fn take(&mut self) -> Option<Option<Move>> {
        let handle = self.handle.as_ref()?;
        if !handle.is_finished() {
            return None;
        }
        let handle = self.handle.take()?;
        handle.join().ok()
    }
}

impl Drop for Thinker {
    fn drop(&mut self) {
        self.stop.store(true, AtomicOrdering::Relaxed);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

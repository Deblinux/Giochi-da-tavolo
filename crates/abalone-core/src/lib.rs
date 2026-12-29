use std::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

pub const RADIUS: i8 = 4;
pub const PUSH_TO_WIN: u8 = 6;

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
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Coord {
    pub q: i8,
    pub r: i8,
}

impl Coord {
    pub const DIRS: [(i8, i8); 6] = [
        (1, 0),
        (1, -1),
        (0, -1),
        (-1, 0),
        (-1, 1),
        (0, 1),
    ];

    pub fn is_valid(self) -> bool {
        let s = -self.q - self.r;
        self.q.abs() <= RADIUS && self.r.abs() <= RADIUS && s.abs() <= RADIUS
    }

    pub fn step(self, dir: usize) -> Self {
        let (dq, dr) = Self::DIRS[dir % 6];
        Self { q: self.q + dq, r: self.r + dr }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Move {
    pub from: Coord,
    pub dir: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Position {
    pub cells: [Option<Color>; 81], // indici (q+4)*9 + (r+4)
    pub turn: Color,
    pub pushed_white: u8, // biglie nere spinte fuori dal Bianco
    pub pushed_black: u8, // biglie bianche spinte fuori dal Nero
}

fn idx_of(c: Coord) -> Option<usize> {
    if !c.is_valid() {
        return None;
    }
    Some(((c.q + RADIUS) as usize) * 9 + ((c.r + RADIUS) as usize))
}

impl Default for Position {
    fn default() -> Self {
        let mut cells = [None; 81];
        for r in -4..=4i8 {
            for q in -4..=4i8 {
                let c = Coord { q, r };
                if !c.is_valid() { continue; }
                let i = idx_of(c).unwrap();
                if r == -4 || r == -3 || (r == -2 && (0..=2).contains(&q)) {
                    cells[i] = Some(Color::Black);
                } else if r == 4 || r == 3 || (r == 2 && (-2..=0).contains(&q)) {
                    cells[i] = Some(Color::White);
                }
            }
        }
        Self {
            cells,
            turn: Color::Black,
            pushed_white: 0,
            pushed_black: 0,
        }
    }
}

impl Position {
    pub fn get(&self, c: Coord) -> Option<Color> {
        idx_of(c).and_then(|i| self.cells[i])
    }

    pub fn pushed(&self, c: Color) -> u8 {
        if c == Color::White { self.pushed_white } else { self.pushed_black }
    }

    pub fn outcome(&self) -> Option<Outcome> {
        if self.pushed_white >= PUSH_TO_WIN {
            Some(Outcome::Win(Color::White))
        } else if self.pushed_black >= PUSH_TO_WIN {
            Some(Outcome::Win(Color::Black))
        } else {
            None
        }
    }

    pub fn apply_move(&self, mv: Move) -> Option<Self> {
        if self.outcome().is_some() || self.get(mv.from) != Some(self.turn) {
            return None;
        }
        let me = self.turn;
        let opp = me.opposite();
        let mut next = *self;

        // Conta fila propria in direzione mv.dir (max 3)
        let mut own_len = 1usize;
        let mut cur = mv.from;
        while own_len < 3 {
            let nxt = cur.step(mv.dir);
            if self.get(nxt) == Some(me) {
                own_len += 1;
                cur = nxt;
            } else {
                break;
            }
        }

        // Controlla eventuale fila avversaria subito dopo
        let mut opp_len = 0usize;
        let mut probe = cur.step(mv.dir);
        while self.get(probe) == Some(opp) {
            opp_len += 1;
            probe = probe.step(mv.dir);
        }

        if opp_len > 0 {
            if opp_len >= own_len || opp_len > 2 {
                return None; // sumito non valido
            }
            if self.get(probe).is_some() {
                return None; // bloccata da ostacolo
            }
            // Spingi fuori o avanti di 1
            if !probe.is_valid() {
                if me == Color::White {
                    next.pushed_white = next.pushed_white.saturating_add(1);
                } else {
                    next.pushed_black = next.pushed_black.saturating_add(1);
                }
            } else {
                next.cells[idx_of(probe)?] = Some(opp);
            }
        } else if self.get(cur.step(mv.dir)).is_some() {
            return None;
        }

        // Avanza la fila propria di 1 passo
        let mut chain = Vec::with_capacity(own_len);
        let mut p = mv.from;
        for _ in 0..own_len {
            chain.push(p);
            p = p.step(mv.dir);
        }
        next.cells[idx_of(mv.from)?] = None;
        for c in chain {
            next.cells[idx_of(c.step(mv.dir))?] = Some(me);
        }

        next.turn = opp;
        Some(next)
    }

    pub fn legal_moves(&self) -> Vec<Move> {
        if self.outcome().is_some() {
            return Vec::new();
        }
        let mut out = Vec::new();
        for r in -RADIUS..=RADIUS {
            for q in -RADIUS..=RADIUS {
                let c = Coord { q, r };
                if self.get(c) != Some(self.turn) {
                    continue;
                }
                for dir in 0..6 {
                    let mv = Move { from: c, dir };
                    if self.apply_move(mv).is_some() {
                        out.push(mv);
                    }
                }
            }
        }
        out
    }

    pub fn evaluate(&self, perspective: Color) -> i32 {
        let opp = perspective.opposite();
        (self.pushed(perspective) as i32 - self.pushed(opp) as i32) * 500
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

    pub fn play_move(&mut self, mv: Move) -> bool {
        let prev = *self.position();
        let Some(next) = prev.apply_move(mv) else { return false };
        self.history_pos.truncate(self.cursor + 1);
        self.notation.truncate(self.cursor);
        let side_ch = if prev.turn == Color::Black { "N" } else { "B" };
        self.notation.push(format!("{side_ch} ({},{}) d{}", mv.from.q, mv.from.r, mv.dir));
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

fn pick_move(root: &Position, limits: Limits, stop: Arc<AtomicBool>) -> Option<Move> {
    let moves = root.legal_moves();
    if moves.is_empty() { return None; }
    let color = root.turn;
    let deadline = Instant::now() + limits.time.max(Duration::from_millis(10));
    let mut best = moves[0];
    let mut best_score = i32::MIN;
    let mut nodes = 0u64;

    for mv in moves {
        if stop.load(AtomicOrdering::Relaxed) || Instant::now() >= deadline { break; }
        if limits.max_nodes > 0 && nodes >= limits.max_nodes { break; }
        nodes += 1;
        let Some(next) = root.apply_move(mv) else { continue };
        let s = next.evaluate(color);
        if s > best_score {
            best_score = s;
            best = mv;
        }
    }
    Some(best)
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
        let stop_t = stop.clone();
        let handle = thread::spawn(move || {
            let res = pick_move(&root, limits, stop_t);
            on_done();
            res
        });
        Self { stop, handle: Some(handle) }
    }

    pub fn take(&mut self) -> Option<Option<Move>> {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disposizione_iniziale_simmetrica() {
        let p = Position::default();
        assert_eq!(p.cells.iter().filter(|&&c| c == Some(Color::Black)).count(), 14);
        for r in -RADIUS..=RADIUS {
            for q in -RADIUS..=RADIUS {
                let (a, b) = (Coord { q, r }, Coord { q: -q, r: -r });
                assert_eq!(p.get(a), p.get(b).map(Color::opposite), "{q},{r}");
            }
        }
    }
}

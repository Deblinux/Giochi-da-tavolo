pub const N: usize = 6;
pub const Q: usize = 3;
pub const SQUARES: usize = N * N;
pub const QUADRANTS: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color { White, Black }

impl Color {
    pub fn other(self) -> Color {
        if self == Color::White { Color::Black } else { Color::White }
    }
}

/// Un turno: posa in `sq`, poi ruota il quadrante `quad` di `dir` (+1 orario, -1 antiorario).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Move { pub sq: usize, pub quad: usize, pub dir: i8 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    pub(crate) cells: [u8; SQUARES],
    pub(crate) turn: Color,
    pub(crate) placed: u8,
    pub(crate) last: Option<Move>,
}

impl Default for Position {
    fn default() -> Self {
        Position { cells: [0; SQUARES], turn: Color::White, placed: 0, last: None }
    }
}

pub fn quadrant_of(sq: usize) -> usize {
    let (r, c) = (sq / N, sq % N);
    (r / Q) * 2 + (c / Q)
}

/// Cella in cui finisce `sq` ruotando il proprio quadrante di `dir` (±90°).
pub fn rotate_cell(sq: usize, dir: i8) -> usize {
    let (r, c) = (sq / N, sq % N);
    let (r0, c0) = ((r / Q) * Q, (c / Q) * Q);
    let (lr, lc) = (r - r0, c - c0);
    let (nr, nc) = if dir > 0 { (lc, Q - 1 - lr) } else { (Q - 1 - lc, lr) };
    (r0 + nr) * N + c0 + nc
}

fn rotate(board: &[u8; SQUARES], quad: usize, dir: i8) -> [u8; SQUARES] {
    let (r0, c0) = ((quad / 2) * Q, (quad % 2) * Q);
    let mut out = *board;
    for lr in 0..Q {
        for lc in 0..Q {
            let from = (r0 + lr) * N + c0 + lc;
            let to = rotate_cell(from, dir);
            out[to] = board[from];
        }
    }
    out
}

fn winning_line(cells: &[u8; SQUARES]) -> Option<[usize; 5]> {
    for r in 0..N {
        for c in 0..=N - 5 {
            let line = [
                r * N + c,
                r * N + c + 1,
                r * N + c + 2,
                r * N + c + 3,
                r * N + c + 4,
            ];
            if line.iter().all(|&sq| cells[sq] != 0 && cells[sq] == cells[line[0]]) {
                return Some(line);
            }
        }
    }
    for c in 0..N {
        for r in 0..=N - 5 {
            let line = [
                r * N + c,
                (r + 1) * N + c,
                (r + 2) * N + c,
                (r + 3) * N + c,
                (r + 4) * N + c,
            ];
            if line.iter().all(|&sq| cells[sq] != 0 && cells[sq] == cells[line[0]]) {
                return Some(line);
            }
        }
    }
    for r in 0..=N - 5 {
        for c in 0..=N - 5 {
            let d = [
                r * N + c,
                (r + 1) * N + c + 1,
                (r + 2) * N + c + 2,
                (r + 3) * N + c + 3,
                (r + 4) * N + c + 4,
            ];
            if d.iter().all(|&sq| cells[sq] != 0 && cells[sq] == cells[d[0]]) {
                return Some(d);
            }
            let a = [
                (r + 4) * N + c,
                (r + 3) * N + c + 1,
                (r + 2) * N + c + 2,
                (r + 1) * N + c + 3,
                r * N + c + 4,
            ];
            if a.iter().all(|&sq| cells[sq] != 0 && cells[sq] == cells[a[0]]) {
                return Some(a);
            }
        }
    }
    None
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome { Win(Color), Draw }

impl Position {
    pub fn turn(&self) -> Color { self.turn }
    pub fn placed(&self) -> u8 { self.placed }
    pub fn last_move(&self) -> Option<Move> { self.last }
    pub fn piece_at(&self, sq: usize) -> Option<Color> {
        if sq >= SQUARES { return None; }
        match self.cells[sq] { 1 => Some(Color::White), 2 => Some(Color::Black), _ => None }
    }
    pub fn code_at(&self, sq: usize) -> u8 {
        if sq >= SQUARES { 0 } else { self.cells[sq] }
    }
    pub fn winning_line(&self) -> Option<[usize; 5]> { winning_line(&self.cells) }
    pub fn outcome(&self) -> Option<Outcome> {
        if let Some(line) = winning_line(&self.cells) {
            return Some(Outcome::Win(if self.cells[line[0]] == 1 { Color::White } else { Color::Black }));
        }
        if self.placed as usize == SQUARES { return Some(Outcome::Draw); }
        None
    }

    pub fn is_legal(&self, m: Move) -> bool {
        m.sq < SQUARES && m.quad < QUADRANTS && m.dir.abs() == 1
            && self.outcome().is_none() && self.cells[m.sq] == 0
    }

    pub fn legal_moves(&self) -> Vec<Move> {
        if self.outcome().is_some() { return Vec::new(); }
        let mut out = Vec::with_capacity(SQUARES * 2 * QUADRANTS);
        for sq in 0..SQUARES {
            if self.cells[sq] != 0 { continue; }
            for quad in 0..QUADRANTS {
                for dir in [-1, 1] {
                    out.push(Move { sq, quad, dir });
                }
            }
        }
        out
    }

    pub fn play(&self, m: Move) -> Option<Position> {
        if !self.is_legal(m) { return None; }
        let mut cells = self.cells;
        cells[m.sq] = if self.turn == Color::White { 1 } else { 2 };
        cells = rotate(&cells, m.quad, m.dir);
        Some(Position { cells, turn: self.turn.other(), placed: self.placed + 1, last: Some(m) })
    }
}

#[derive(Clone)]
pub struct Game {
    positions: Vec<Position>,
    moves: Vec<Move>,
    notation: Vec<String>,
    cursor: usize,
}

fn notation(m: Move) -> String {
    format!(
        "{}{}Q{}{}",
        (b'a' + (m.sq % N) as u8) as char,
        m.sq / N + 1,
        m.quad + 1,
        if m.dir > 0 { "+" } else { "-" }
    )
}

impl Default for Game {
    fn default() -> Self {
        Game { positions: vec![Position::default()], moves: Vec::new(), notation: Vec::new(), cursor: 0 }
    }
}

impl Game {
    pub fn new() -> Self { Self::default() }
    pub fn position(&self) -> &Position { &self.positions[self.cursor] }
    pub fn cursor(&self) -> usize { self.cursor }
    pub fn history(&self) -> &[String] { &self.notation }
    pub fn last_move(&self) -> Option<Move> { self.cursor.checked_sub(1).map(|i| self.moves[i]) }
    pub fn goto(&mut self, ply: usize) { self.cursor = ply.min(self.moves.len()); }

    /// Muovendo da una posizione passata si scarta il seguito.
    pub fn play(&mut self, m: Move) -> bool {
        let Some(next) = self.position().play(m) else { return false };
        self.positions.truncate(self.cursor + 1);
        self.moves.truncate(self.cursor);
        self.notation.truncate(self.cursor);
        self.positions.push(next);
        self.moves.push(m);
        self.notation.push(notation(m));
        self.cursor += 1;
        true
    }

    pub fn outcome(&self) -> Option<Outcome> { self.position().outcome() }
}

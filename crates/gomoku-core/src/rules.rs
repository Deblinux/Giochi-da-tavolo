pub const SIZE: usize = 15;
pub const CELLS: usize = SIZE * SIZE;
pub const WIN_LEN: usize = 5;

const DIRS: [(i32, i32); 4] = [(1, 0), (0, 1), (1, 1), (1, -1)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color { White, Black }

impl Color {
    pub fn other(self) -> Color {
        if self == Color::White { Color::Black } else { Color::White }
    }
}

pub(crate) fn code(c: Color) -> u8 { if c == Color::White { 1 } else { 2 } }

pub(crate) fn decode(v: u8) -> Option<Color> {
    match v { 1 => Some(Color::White), 2 => Some(Color::Black), _ => None }
}

fn five_at(cells: &[u8; CELLS], row: usize, col: usize, who: u8) -> bool {
    for (dr, dc) in DIRS {
        let mut count = 1;
        for sign in [-1, 1] {
            let mut r = row as i32 + dr * sign;
            let mut c = col as i32 + dc * sign;
            while (0..SIZE as i32).contains(&r) && (0..SIZE as i32).contains(&c)
                && cells[r as usize * SIZE + c as usize] == who
            {
                count += 1;
                r += dr * sign;
                c += dc * sign;
            }
        }
        if count >= WIN_LEN { return true; }
    }
    false
}

/// Riga 0 = fondo, colonna 0 = sinistra.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    pub(crate) cells: [u8; CELLS],
    pub(crate) stones: u16,
    pub(crate) last: Option<usize>,
}

impl Default for Position {
    fn default() -> Self { Position { cells: [0; CELLS], stones: 0, last: None } }
}

impl Position {
    pub fn side_to_move(&self) -> Color {
        if self.stones % 2 == 0 { Color::White } else { Color::Black }
    }

    pub fn disc_at(&self, row: usize, col: usize) -> Option<Color> {
        if row >= SIZE || col >= SIZE { return None; }
        decode(self.cells[row * SIZE + col])
    }

    pub fn last_move(&self) -> Option<(usize, usize)> {
        self.last.map(|sq| (sq / SIZE, sq % SIZE))
    }

    pub fn winner(&self) -> Option<Color> {
        if let Some(sq) = self.last {
            let who = self.cells[sq];
            return if who != 0 && five_at(&self.cells, sq / SIZE, sq % SIZE, who) {
                decode(who)
            } else { None };
        }
        for sq in 0..CELLS {
            let who = self.cells[sq];
            if who != 0 && five_at(&self.cells, sq / SIZE, sq % SIZE, who) { return decode(who); }
        }
        None
    }

    pub fn is_full(&self) -> bool { self.stones as usize == CELLS }

    /// `None` se la casa è occupata, fuori tavoliere o la partita è finita.
    pub fn play(&self, row: usize, col: usize) -> Option<Position> {
        if row >= SIZE || col >= SIZE { return None; }
        self.play_sq(row * SIZE + col)
    }

    pub(crate) fn play_sq(&self, sq: usize) -> Option<Position> {
        if sq >= CELLS || self.cells[sq] != 0 || self.winner().is_some() { return None; }
        let mut p = *self;
        p.cells[sq] = code(self.side_to_move());
        p.stones += 1;
        p.last = Some(sq);
        Some(p)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome { Win(Color), Draw }

#[derive(Clone)]
pub struct Game {
    positions: Vec<Position>,
    moves: Vec<usize>,
    notation: Vec<String>,
    cursor: usize,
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
    pub fn last_move(&self) -> Option<(usize, usize)> { self.cursor.checked_sub(1).and_then(|i| self.positions[i].last_move()) }
    pub fn goto(&mut self, ply: usize) { self.cursor = ply.min(self.moves.len()); }

    /// Muovendo da una posizione passata si scarta il seguito.
    pub fn play(&mut self, row: usize, col: usize) -> bool {
        let Some(next) = self.position().play(row, col) else { return false };
        self.positions.truncate(self.cursor + 1);
        self.moves.truncate(self.cursor);
        self.notation.truncate(self.cursor);
        self.positions.push(next);
        self.moves.push(row * SIZE + col);
        self.notation.push(format!("{}{}", (b'A' + col as u8) as char, row + 1));
        self.cursor += 1;
        true
    }

    pub fn outcome(&self) -> Option<Outcome> {
        let p = self.position();
        p.winner().map(Outcome::Win).or_else(|| p.is_full().then_some(Outcome::Draw))
    }
}

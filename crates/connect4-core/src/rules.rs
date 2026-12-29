pub const COLS: usize = 7;
pub const ROWS: usize = 6;
/// Ogni colonna occupa 7 bit: 6 caselle più una sentinella.
pub(crate) const H: usize = ROWS + 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color { White, Black }

pub(crate) fn has_four(b: u64) -> bool {
    [1, H - 1, H, H + 1].iter().any(|&d| {
        let pairs = b & (b >> d);
        pairs & (pairs >> (2 * d)) != 0
    })
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Position {
    pub(crate) white: u64,
    pub(crate) black: u64,
}

impl Position {
    pub fn side_to_move(&self) -> Color {
        if (self.white | self.black).count_ones() % 2 == 0 { Color::White } else { Color::Black }
    }

    /// Riga 0 = fondo.
    pub fn disc_at(&self, col: usize, row: usize) -> Option<Color> {
        let bit = 1u64 << (col * H + row);
        if self.white & bit != 0 { Some(Color::White) }
        else if self.black & bit != 0 { Some(Color::Black) }
        else { None }
    }

    pub fn height(&self, col: usize) -> usize {
        ((self.white | self.black) >> (col * H) & 0x3f).count_ones() as usize
    }

    pub fn winner(&self) -> Option<Color> {
        if has_four(self.white) { Some(Color::White) }
        else if has_four(self.black) { Some(Color::Black) }
        else { None }
    }

    pub fn is_full(&self) -> bool { (self.white | self.black).count_ones() as usize == COLS * ROWS }

    /// `None` se la colonna è piena o la partita è finita.
    pub fn play(&self, col: usize) -> Option<Position> {
        if col >= COLS || self.height(col) >= ROWS || self.winner().is_some() { return None; }
        let bit = 1u64 << (col * H + self.height(col));
        let mut p = *self;
        match self.side_to_move() {
            Color::White => p.white |= bit,
            Color::Black => p.black |= bit,
        }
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
    pub fn last_column(&self) -> Option<usize> { self.cursor.checked_sub(1).map(|i| self.moves[i]) }
    pub fn goto(&mut self, ply: usize) { self.cursor = ply.min(self.moves.len()); }

    /// Muovendo da una posizione passata si scarta il seguito.
    pub fn play(&mut self, col: usize) -> bool {
        let Some(next) = self.position().play(col) else { return false };
        self.positions.truncate(self.cursor + 1);
        self.moves.truncate(self.cursor);
        self.notation.truncate(self.cursor);
        self.positions.push(next);
        self.moves.push(col);
        self.notation.push((col + 1).to_string());
        self.cursor += 1;
        true
    }

    pub fn outcome(&self) -> Option<Outcome> {
        let p = self.position();
        p.winner().map(Outcome::Win).or_else(|| p.is_full().then_some(Outcome::Draw))
    }
}

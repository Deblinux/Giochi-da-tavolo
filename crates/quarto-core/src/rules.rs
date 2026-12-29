pub const SIZE: usize = 4;
pub const SQUARES: usize = SIZE * SIZE;
pub const PIECES: usize = 16;
pub const ALL_PIECES: u16 = 0xFFFF;

pub(crate) const LINES: [[usize; SIZE]; 10] = [
    [0, 1, 2, 3], [4, 5, 6, 7], [8, 9, 10, 11], [12, 13, 14, 15],
    [0, 4, 8, 12], [1, 5, 9, 13], [2, 6, 10, 14], [3, 7, 11, 15],
    [0, 5, 10, 15], [3, 6, 9, 12],
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color { White, Black }

impl Color {
    pub fn other(self) -> Color {
        if self == Color::White { Color::Black } else { Color::White }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move { Give(u8), Place(usize) }

/// Riga 0 = alto, colonna 0 = sinistra.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    pub(crate) board: [Option<u8>; SQUARES],
    pub(crate) available: u16,
    pub(crate) pending: Option<u8>,
    pub(crate) turn: Color,
    pub(crate) last: Option<Move>,
}

impl Default for Position {
    fn default() -> Self {
        Position { board: [None; SQUARES], available: ALL_PIECES, pending: None, turn: Color::White, last: None }
    }
}

impl Position {
    pub fn turn(&self) -> Color { self.turn }
    pub fn available(&self) -> u16 { self.available }
    pub fn pending(&self) -> Option<u8> { self.pending }
    pub fn last_move(&self) -> Option<Move> { self.last }
    pub fn piece_at(&self, sq: usize) -> Option<u8> {
        if sq >= SQUARES { None } else { self.board[sq] }
    }
    pub fn placed(&self) -> usize { SQUARES - self.available.count_ones() as usize }

    /// Quattro pezzi allineati con almeno un attributo in comune.
    pub fn winning_line(&self) -> Option<[usize; SIZE]> {
        for line in LINES {
            if line.iter().any(|&sq| self.board[sq].is_none()) { continue; }
            let first = self.board[line[0]].unwrap();
            let mut diff = 0u8;
            for &sq in &line[1..] { diff |= first ^ self.board[sq].unwrap(); }
            if diff != 0xF { return Some(line); }
        }
        None
    }

    pub fn outcome(&self) -> Option<Outcome> {
        if self.winning_line().is_some() { return Some(Outcome::Win(self.turn)); }
        if self.pending.is_none() && self.available == 0 { return Some(Outcome::Draw); }
        None
    }

    pub fn legal_moves(&self) -> Vec<Move> {
        if self.outcome().is_some() { return Vec::new(); }
        if self.pending.is_some() {
            (0..SQUARES).filter(|&sq| self.board[sq].is_none()).map(Move::Place).collect()
        } else {
            (0..PIECES as u8).filter(|&p| self.available >> p & 1 != 0).map(Move::Give).collect()
        }
    }

    /// Con `pending` si posa il pezzo ricevuto, altrimenti si sceglie il pezzo da passare.
    pub fn play(&self, m: Move) -> Option<Position> {
        if self.outcome().is_some() { return None; }
        let mut p = *self;
        match (self.pending, m) {
            (None, Move::Give(piece)) => {
                if piece >= PIECES as u8 || self.available >> piece & 1 == 0 { return None; }
                p.available &= !(1u16 << piece);
                p.pending = Some(piece);
                p.turn = self.turn.other();
            }
            (Some(piece), Move::Place(sq)) => {
                if sq >= SQUARES || self.board[sq].is_some() { return None; }
                p.board[sq] = Some(piece);
                p.pending = None;
                // chi posa passa il pezzo successivo all'avversario
            }
            _ => return None,
        }
        p.last = Some(m);
        Some(p)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome { Win(Color), Draw }

#[derive(Clone)]
pub struct Game {
    positions: Vec<Position>,
    moves: Vec<Move>,
    notation: Vec<String>,
    cursor: usize,
}

fn notation(m: Move) -> String {
    match m {
        Move::Give(p) => format!("g{:x}", p),
        Move::Place(sq) => format!("{}{}", (b'a' + (sq % SIZE) as u8) as char, sq / SIZE + 1),
    }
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

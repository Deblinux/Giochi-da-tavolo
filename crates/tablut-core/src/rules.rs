pub const N: usize = 9;
const CELLS: usize = N * N;
pub(crate) const EMPTY: u8 = 0;
pub(crate) const WHITE: u8 = 1;
pub(crate) const BLACK: u8 = 2;
pub(crate) const KING: u8 = 3;
const DIRS: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color { White, Black }

impl Color {
    pub fn other(self) -> Color {
        if self == Color::White { Color::Black } else { Color::White }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Move { pub from: usize, pub to: usize }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    pub(crate) cells: [u8; CELLS],
    pub(crate) turn: Color,
    pub(crate) white: u8,
    pub(crate) black: u8,
    pub(crate) last: Option<Move>,
    pub(crate) quiet: u16,
}

impl Default for Position {
    fn default() -> Self {
        let mut cells = [EMPTY; CELLS];
        cells[4 * N + 4] = KING;
        for dr in -1..=1 {
            for dc in -1..=1 {
                if dr != 0 || dc != 0 { cells[(4 + dr) as usize * N + (4 + dc) as usize] = WHITE; }
            }
        }
        for &i in &[2, 3, 5, 6] {
            cells[i] = BLACK;
            cells[8 * N + i] = BLACK;
            cells[i * N] = BLACK;
            cells[i * N + 8] = BLACK;
        }
        Position { cells, turn: Color::White, white: 8, black: 16, last: None, quiet: 0 }
    }
}

impl Position {
    pub fn turn(&self) -> Color { self.turn }
    pub fn scores(&self) -> (u8, u8) { (self.white, self.black) }
    pub fn last_move(&self) -> Option<Move> { self.last }
    pub fn king_square(&self) -> Option<usize> { self.cells.iter().position(|&p| p == KING) }
    pub fn piece_at(&self, row: usize, col: usize) -> Option<&'static str> {
        if row >= N || col >= N { return None; }
        match self.cells[row * N + col] {
            WHITE => Some("Bianco"), BLACK => Some("Nero"), KING => Some("Re"), _ => None,
        }
    }
    pub fn code_at(&self, row: usize, col: usize) -> u8 {
        if row >= N || col >= N { EMPTY } else { self.cells[row * N + col] }
    }

    fn own(&self, sq: usize) -> bool {
        let p = self.cells[sq];
        (self.turn == Color::White && (p == WHITE || p == KING)) || (self.turn == Color::Black && p == BLACK)
    }

    pub fn is_legal(&self, m: Move) -> bool {
        if m.from >= CELLS || m.to >= CELLS || !self.own(m.from) || self.cells[m.to] != EMPTY { return false; }
        let (fr, fc) = (m.from / N, m.from % N);
        let (tr, tc) = (m.to / N, m.to % N);
        if (fr != tr && fc != tc) || (fr == tr && fc == tc) { return false; }
        let (dr, dc) = ((tr as i32 - fr as i32).signum(), (tc as i32 - fc as i32).signum());
        let (mut r, mut c) = (fr as i32 + dr, fc as i32 + dc);
        while (r, c) != (tr as i32, tc as i32) {
            if self.cells[r as usize * N + c as usize] != EMPTY { return false; }
            r += dr;
            c += dc;
        }
        true
    }

    pub fn legal_moves(&self) -> Vec<Move> {
        let mut out = Vec::new();
        for from in 0..CELLS {
            if !self.own(from) { continue; }
            let (r, c) = (from / N, from % N);
            for (dr, dc) in DIRS {
                let (mut nr, mut nc) = (r as i32 + dr, c as i32 + dc);
                while (0..N as i32).contains(&nr) && (0..N as i32).contains(&nc) {
                    let to = nr as usize * N + nc as usize;
                    if self.cells[to] != EMPTY { break; }
                    out.push(Move { from, to });
                    nr += dr;
                    nc += dc;
                }
            }
        }
        out
    }

    fn occupied_by(&self, r: i32, c: i32, who: u8) -> bool {
        if !(0..N as i32).contains(&r) || !(0..N as i32).contains(&c) { return false; }
        self.cells[r as usize * N + c as usize] == who
    }

    fn king_captured(&self) -> bool {
        let Some(k) = self.king_square() else { return true; };
        let (r, c) = (k / N, k % N);
        DIRS.iter().all(|&(dr, dc)| {
            let (nr, nc) = (r as i32 + dr, c as i32 + dc);
            !(0..N as i32).contains(&nr) || !(0..N as i32).contains(&nc)
                || self.cells[nr as usize * N + nc as usize] == BLACK
        })
    }

    pub fn outcome(&self) -> Option<Outcome> {
        let k = self.king_square();
        let Some(k) = k else { return Some(Outcome::Win(Color::Black)) };
        let (r, c) = (k / N, k % N);
        if r == 0 || r == N - 1 || c == 0 || c == N - 1 { return Some(Outcome::Win(Color::White)); }
        if self.king_captured() { return Some(Outcome::Win(Color::Black)); }
        if self.black == 0 { return Some(Outcome::Win(Color::White)); }
        if self.quiet >= 100 { return Some(Outcome::Draw); }
        if self.legal_moves().is_empty() { return Some(Outcome::Win(self.turn.other())); }
        None
    }

    pub fn play(&self, m: Move) -> Option<Position> {
        if self.outcome().is_some() || !self.is_legal(m) { return None; }
        let mut p = *self;
        let mover = p.cells[m.from];
        p.cells[m.to] = mover;
        p.cells[m.from] = EMPTY;
        let captor = if mover == WHITE || mover == KING { WHITE } else { BLACK };
        // cattura solo chi è chiuso dal pezzo appena mosso
        let mut captured = 0;
        for (dr, dc) in DIRS {
            let (r, c) = ((m.to / N) as i32 + dr, (m.to % N) as i32 + dc);
            if !p.occupied_by(r, c, if captor == WHITE { BLACK } else { WHITE }) { continue; }
            let (br, bc) = (r + dr, c + dc);
            let outside = !(0..N as i32).contains(&br) || !(0..N as i32).contains(&bc);
            if outside || p.occupied_by(br, bc, captor) || (captor == WHITE && p.occupied_by(br, bc, KING)) {
                p.cells[r as usize * N + c as usize] = EMPTY;
                captured += 1;
            }
        }
        if captor == WHITE { p.black -= captured; } else { p.white -= captured; }
        p.turn = p.turn.other();
        p.last = Some(m);
        p.quiet = if captured > 0 { 0 } else { p.quiet + 1 };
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
    format!("{}{}{}{}", (b'a' + (m.from % N) as u8) as char, m.from / N + 1,
        (b'a' + (m.to % N) as u8) as char, m.to / N + 1)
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

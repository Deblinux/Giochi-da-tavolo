use crate::pieces::{orientations, PIECES};

pub const SIZE: usize = 14;
/// Le due caselle di partenza (colonna, riga).
pub const STARTS: [(usize, usize); 2] = [(4, 4), (9, 9)];
const ALL_PIECES: u32 = (1 << PIECES) - 1;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Color {
    White,
    Black,
}

impl Color {
    pub fn opposite(self) -> Color {
        match self {
            Color::White => Color::Black,
            Color::Black => Color::White,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Move {
    pub piece: usize,
    pub orient: usize,
    /// angolo in alto a sinistra del riquadro del pezzo
    pub x: usize,
    pub y: usize,
}

impl Move {
    pub fn cells(self) -> impl Iterator<Item = (usize, usize)> {
        orientations(self.piece)[self.orient].cells.iter().map(move |&(x, y)| (self.x + x as usize, self.y + y as usize))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Position {
    board: [Option<Color>; SIZE * SIZE],
    side: Color,
    remaining: [u32; 2],
    /// vero se l'ultimo pezzo posato da quel lato è stato il monomino
    mono_last: [bool; 2],
    over: bool,
}

impl Default for Position {
    fn default() -> Self {
        Position {
            board: [None; SIZE * SIZE],
            side: Color::White,
            remaining: [ALL_PIECES; 2],
            mono_last: [false; 2],
            over: false,
        }
    }
}

const EDGES: [(isize, isize); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
const CORNERS: [(isize, isize); 4] = [(1, 1), (-1, 1), (1, -1), (-1, -1)];

impl Position {
    pub fn side_to_move(&self) -> Color { self.side }
    pub fn is_over(&self) -> bool { self.over }
    pub fn cell(&self, x: usize, y: usize) -> Option<Color> { self.board[y * SIZE + x] }
    pub fn has_piece(&self, c: Color, piece: usize) -> bool { (self.remaining[c as usize] >> piece) & 1 != 0 }

    fn at(&self, x: isize, y: isize) -> Option<Color> {
        if x < 0 || y < 0 || x >= SIZE as isize || y >= SIZE as isize {
            return None;
        }
        self.board[y as usize * SIZE + x as usize]
    }

    fn first_turn(&self, c: Color) -> bool { self.remaining[c as usize] == ALL_PIECES }

    /// Casella libera su cui `c` può appoggiare un angolo.
    pub fn is_anchor(&self, c: Color, x: usize, y: usize) -> bool {
        if self.cell(x, y).is_some() {
            return false;
        }
        if self.first_turn(c) {
            return STARTS.contains(&(x, y));
        }
        let (x, y) = (x as isize, y as isize);
        EDGES.iter().all(|&(dx, dy)| self.at(x + dx, y + dy) != Some(c))
            && CORNERS.iter().any(|&(dx, dy)| self.at(x + dx, y + dy) == Some(c))
    }

    fn fits(&self, c: Color, m: Move) -> bool {
        let mut anchored = false;
        for (x, y) in m.cells() {
            if x >= SIZE || y >= SIZE || self.cell(x, y).is_some() {
                return false;
            }
            if EDGES.iter().any(|&(dx, dy)| self.at(x as isize + dx, y as isize + dy) == Some(c)) {
                return false;
            }
            anchored |= self.is_anchor(c, x, y);
        }
        anchored
    }

    pub fn is_legal(&self, m: Move) -> bool {
        !self.over
            && m.piece < PIECES
            && m.orient < orientations(m.piece).len()
            && self.has_piece(self.side, m.piece)
            && self.fits(self.side, m)
    }

    fn anchors(&self, c: Color) -> Vec<(usize, usize)> {
        (0..SIZE * SIZE).map(|i| (i % SIZE, i / SIZE)).filter(|&(x, y)| self.is_anchor(c, x, y)).collect()
    }

    /// Visita le mosse di `c` (anche ripetute) finché `visit` restituisce vero.
    fn visit_moves(&self, c: Color, mut visit: impl FnMut(Move) -> bool) {
        let anchors = self.anchors(c);
        for piece in (0..PIECES).rev().filter(|&p| self.has_piece(c, p)) {
            for (orient, o) in orientations(piece).iter().enumerate() {
                for &(ax, ay) in &anchors {
                    for &(dx, dy) in &o.cells {
                        let (Some(x), Some(y)) = (ax.checked_sub(dx as usize), ay.checked_sub(dy as usize)) else { continue };
                        let m = Move { piece, orient, x, y };
                        if self.fits(c, m) && !visit(m) {
                            return;
                        }
                    }
                }
            }
        }
    }

    pub fn moves_for(&self, c: Color) -> Vec<Move> {
        let mut out = Vec::new();
        self.visit_moves(c, |m| {
            out.push(m);
            true
        });
        out.sort_unstable_by_key(|m| (m.piece, m.orient, m.y, m.x));
        out.dedup();
        out
    }

    pub fn legal_moves(&self) -> Vec<Move> {
        if self.over { Vec::new() } else { self.moves_for(self.side) }
    }

    pub fn can_move(&self, c: Color) -> bool {
        let mut found = false;
        self.visit_moves(c, |_| {
            found = true;
            false
        });
        found
    }

    /// Posa il pezzo; il turno resta a chi muove se l'avversario non può più giocare.
    pub fn apply(&self, m: Move) -> Option<Position> {
        if !self.is_legal(m) {
            return None;
        }
        let mut next = *self;
        let me = self.side;
        for (x, y) in m.cells() {
            next.board[y * SIZE + x] = Some(me);
        }
        next.remaining[me as usize] &= !(1 << m.piece);
        next.mono_last[me as usize] = m.piece == 0;
        if next.can_move(me.opposite()) {
            next.side = me.opposite();
        } else if !next.can_move(me) {
            next.over = true;
        }
        Some(next)
    }

    /// Caselle dei pezzi non ancora posati.
    pub fn squares_left(&self, c: Color) -> i32 {
        (0..PIECES).filter(|&p| self.has_piece(c, p)).map(|p| orientations(p)[0].cells.len() as i32).sum()
    }

    /// -1 per casella rimasta; +15 se posati tutti, +5 se il monomino è stato l'ultimo.
    pub fn score(&self, c: Color) -> i32 {
        if self.remaining[c as usize] != 0 {
            return -self.squares_left(c);
        }
        15 + if self.mono_last[c as usize] { 5 } else { 0 }
    }

    pub(crate) fn anchor_count(&self, c: Color) -> i32 { self.anchors(c).len() as i32 }
}

#[derive(Clone, Debug)]
pub struct Game {
    positions: Vec<Position>,
    notation: Vec<String>,
    cursor: usize,
}

impl Default for Game {
    fn default() -> Self {
        Game { positions: vec![Position::default()], notation: Vec::new(), cursor: 0 }
    }
}

impl Game {
    pub fn position(&self) -> &Position { &self.positions[self.cursor] }
    pub fn history(&self) -> &[String] { &self.notation }
    pub fn cursor(&self) -> usize { self.cursor }
    pub fn goto(&mut self, ply: usize) { self.cursor = ply.min(self.notation.len()); }

    pub fn play(&mut self, m: Move) -> bool {
        let side = self.position().side;
        let Some(next) = self.position().apply(m) else { return false };
        self.positions.truncate(self.cursor + 1);
        self.notation.truncate(self.cursor);
        let who = if side == Color::White { "B" } else { "N" };
        let col = (b'A' + m.x as u8) as char;
        let size = orientations(m.piece)[0].cells.len();
        self.notation.push(format!("{who} #{} ({size}) {col}{}", m.piece + 1, m.y + 1));
        self.positions.push(next);
        self.cursor += 1;
        true
    }
}

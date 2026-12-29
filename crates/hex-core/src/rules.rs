pub const SIZE: usize = 11;
pub const N: usize = SIZE * SIZE;

/// Il Nero (che apre) collega riga 1 e riga 11; il Bianco colonna A e colonna K.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Color {
    Black,
    White,
}

impl Color {
    pub fn opposite(self) -> Color {
        match self {
            Color::Black => Color::White,
            Color::White => Color::Black,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Move {
    Play(usize),
    /// Regola dello scambio: il Bianco si appropria dell'apertura, specchiata sulla diagonale.
    Swap,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Position {
    cells: [Option<Color>; N],
    side: Color,
    ply: u16,
    last: Option<usize>,
    winner: Option<Color>,
}

impl Default for Position {
    fn default() -> Self {
        Position { cells: [None; N], side: Color::Black, ply: 0, last: None, winner: None }
    }
}

pub(crate) fn neighbors(p: usize) -> impl Iterator<Item = usize> {
    let (r, c) = ((p / SIZE) as i32, (p % SIZE) as i32);
    [(-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0)].into_iter().filter_map(move |(dr, dc)| {
        let (y, x) = (r + dr, c + dc);
        (y >= 0 && x >= 0 && y < SIZE as i32 && x < SIZE as i32).then(|| y as usize * SIZE + x as usize)
    })
}

/// Vero se `color` unisce i suoi due lati.
pub(crate) fn connected(cells: &[Option<Color>; N], color: Color) -> bool {
    let mut seen = [false; N];
    let mut stack = [0; N];
    let mut len = 0;
    for i in 0..SIZE {
        let p = if color == Color::Black { i } else { i * SIZE };
        if cells[p] == Some(color) {
            seen[p] = true;
            stack[len] = p;
            len += 1;
        }
    }
    while len > 0 {
        len -= 1;
        let p = stack[len];
        let line = if color == Color::Black { p / SIZE } else { p % SIZE };
        if line == SIZE - 1 {
            return true;
        }
        for q in neighbors(p) {
            if !seen[q] && cells[q] == Some(color) {
                seen[q] = true;
                stack[len] = q;
                len += 1;
            }
        }
    }
    false
}

impl Position {
    pub fn side_to_move(&self) -> Color { self.side }
    pub fn stone(&self, p: usize) -> Option<Color> { self.cells[p] }
    pub fn last_move(&self) -> Option<usize> { self.last }
    pub fn winner(&self) -> Option<Color> { self.winner }
    pub fn can_swap(&self) -> bool { self.ply == 1 }
    pub(crate) fn cells(&self) -> &[Option<Color>; N] { &self.cells }

    pub fn apply(&self, mv: Move) -> Option<Position> {
        if self.winner.is_some() {
            return None;
        }
        let mut next = *self;
        let at = match mv {
            Move::Play(p) => {
                if p >= N || self.cells[p].is_some() {
                    return None;
                }
                p
            }
            Move::Swap => {
                let first = self.last.filter(|_| self.can_swap())?;
                next.cells[first] = None;
                (first % SIZE) * SIZE + first / SIZE
            }
        };
        next.cells[at] = Some(self.side);
        next.last = Some(at);
        next.ply += 1;
        next.side = self.side.opposite();
        next.winner = connected(&next.cells, self.side).then_some(self.side);
        Some(next)
    }
}

fn point_name(p: usize) -> String {
    format!("{}{}", (b'A' + (p % SIZE) as u8) as char, p / SIZE + 1)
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

    pub fn play(&mut self, mv: Move) -> bool {
        let Some(next) = self.position().apply(mv) else { return false };
        self.positions.truncate(self.cursor + 1);
        self.notation.truncate(self.cursor);
        self.notation.push(match mv {
            Move::Play(p) => point_name(p),
            Move::Swap => "scambio".into(),
        });
        self.positions.push(next);
        self.cursor += 1;
        true
    }
}

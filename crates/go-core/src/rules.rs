pub const SIZE: usize = 9;
pub const N: usize = SIZE * SIZE;
/// Compenso al Bianco per giocare secondo (il mezzo punto esclude la patta).
pub const KOMI: f32 = 7.5;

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
    Pass,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Position {
    cells: [Option<Color>; N],
    side: Color,
    /// passaggi consecutivi: con due la partita finisce
    passes: u8,
    /// punto vietato dal ko semplice
    ko: Option<usize>,
    /// pietre catturate da [Nero, Bianco]
    captures: [u16; 2],
    last: Option<Move>,
}

impl Default for Position {
    fn default() -> Self {
        Position { cells: [None; N], side: Color::Black, passes: 0, ko: None, captures: [0; 2], last: None }
    }
}

pub(crate) fn neighbors(p: usize) -> impl Iterator<Item = usize> {
    let (r, c) = (p / SIZE, p % SIZE);
    [
        (r > 0).then(|| p - SIZE),
        (r + 1 < SIZE).then(|| p + SIZE),
        (c > 0).then(|| p - 1),
        (c + 1 < SIZE).then(|| p + 1),
    ]
    .into_iter()
    .flatten()
}

/// Gruppo che contiene `start`: scrive le pietre in `out` e restituisce (pietre, ha libertà).
fn group(cells: &[Option<Color>; N], start: usize, out: &mut [usize; N]) -> (usize, bool) {
    let color = cells[start];
    let mut seen = [false; N];
    let (mut len, mut next, mut free) = (1, 0, false);
    out[0] = start;
    seen[start] = true;
    while next < len {
        for q in neighbors(out[next]) {
            if cells[q].is_none() {
                free = true;
            } else if cells[q] == color && !seen[q] {
                seen[q] = true;
                out[len] = q;
                len += 1;
            }
        }
        next += 1;
    }
    (len, free)
}

impl Position {
    pub fn side_to_move(&self) -> Color { self.side }
    pub fn stone(&self, p: usize) -> Option<Color> { self.cells[p] }
    pub fn passes(&self) -> u8 { self.passes }
    pub fn last_move(&self) -> Option<Move> { self.last }
    pub fn captures(&self, c: Color) -> u16 { self.captures[c as usize] }
    pub fn is_over(&self) -> bool { self.passes >= 2 }

    /// Applica la mossa secondo occupazione, ko semplice e suicidio (non il superko).
    pub fn apply(&self, mv: Move) -> Option<Position> {
        if self.is_over() {
            return None;
        }
        let mut next = *self;
        next.side = self.side.opposite();
        next.last = Some(mv);
        next.ko = None;
        let Move::Play(p) = mv else {
            next.passes += 1;
            return Some(next);
        };
        if p >= N || self.cells[p].is_some() || self.ko == Some(p) {
            return None;
        }
        next.passes = 0;
        next.cells[p] = Some(self.side);
        let mut stones = [0; N];
        let (mut taken, mut taken_at) = (0, 0);
        for q in neighbors(p) {
            if next.cells[q] == Some(self.side.opposite()) {
                let (len, free) = group(&next.cells, q, &mut stones);
                if !free {
                    for &s in &stones[..len] {
                        next.cells[s] = None;
                    }
                    taken += len;
                    taken_at = q;
                }
            }
        }
        let (len, free) = group(&next.cells, p, &mut stones);
        if !free {
            return None; // suicidio
        }
        if taken == 1 && len == 1 && neighbors(p).filter(|&q| next.cells[q].is_none()).count() == 1 {
            next.ko = Some(taken_at);
        }
        next.captures[self.side as usize] += taken as u16;
        Some(next)
    }

    /// Occhio "vero" di `color`: riempirlo è quasi sempre un errore.
    pub(crate) fn is_eye(&self, p: usize, color: Color) -> bool {
        if self.cells[p].is_some() || neighbors(p).any(|q| self.cells[q] != Some(color)) {
            return false;
        }
        let (r, c) = ((p / SIZE) as i32, (p % SIZE) as i32);
        let (mut enemy, mut off) = (0, false);
        for (dr, dc) in [(-1, -1), (-1, 1), (1, -1), (1, 1)] {
            let (y, x) = (r + dr, c + dc);
            if y < 0 || x < 0 || y >= SIZE as i32 || x >= SIZE as i32 {
                off = true;
            } else if self.cells[y as usize * SIZE + x as usize] == Some(color.opposite()) {
                enemy += 1;
            }
        }
        enemy + usize::from(off) < 2
    }

    /// Area di [Nero, Bianco]: pietre più punti vuoti che toccano un solo colore.
    pub fn area(&self) -> [u16; 2] {
        let mut area = [0u16; 2];
        let mut seen = [false; N];
        for p in 0..N {
            if let Some(c) = self.cells[p] {
                area[c as usize] += 1;
            } else if !seen[p] {
                let mut region = vec![p];
                let mut touches = [false; 2];
                seen[p] = true;
                let mut i = 0;
                while i < region.len() {
                    for q in neighbors(region[i]) {
                        match self.cells[q] {
                            Some(c) => touches[c as usize] = true,
                            None if !seen[q] => {
                                seen[q] = true;
                                region.push(q);
                            }
                            None => {}
                        }
                    }
                    i += 1;
                }
                if touches[0] != touches[1] {
                    area[usize::from(touches[1])] += region.len() as u16;
                }
            }
        }
        area
    }

    /// Chi è in vantaggio col conteggio ad area e komi.
    pub fn leader(&self) -> Color {
        let [b, w] = self.area();
        if f32::from(b) > f32::from(w) + KOMI { Color::Black } else { Color::White }
    }

    /// Chiave delle sole pietre, per il superko posizionale.
    pub(crate) fn key(&self) -> u64 {
        self.cells.iter().fold(0xcbf2_9ce4_8422_2325, |h, c| {
            (h ^ c.map_or(1, |c| c as u64 + 2)).wrapping_mul(0x0100_0000_01b3)
        })
    }

    #[cfg(test)]
    pub(crate) fn from_stones(black: &[usize], white: &[usize], side: Color) -> Position {
        let mut p = Position { side, ..Position::default() };
        for &s in black {
            p.cells[s] = Some(Color::Black);
        }
        for &s in white {
            p.cells[s] = Some(Color::White);
        }
        p
    }
}

/// Nome del punto (la colonna I si salta, riga 1 in basso).
fn point_name(p: usize) -> String {
    let col = b"ABCDEFGHJ"[p % SIZE] as char;
    format!("{col}{}", p / SIZE + 1)
}

#[derive(Clone, Debug)]
pub struct Game {
    positions: Vec<Position>,
    notation: Vec<String>,
    cursor: usize,
}

impl Default for Game {
    fn default() -> Self { Game::from_position(Position::default()) }
}

impl Game {
    pub(crate) fn from_position(p: Position) -> Game {
        Game { positions: vec![p], notation: Vec::new(), cursor: 0 }
    }
    pub fn position(&self) -> &Position { &self.positions[self.cursor] }
    pub fn history(&self) -> &[String] { &self.notation }
    pub fn cursor(&self) -> usize { self.cursor }
    pub fn goto(&mut self, ply: usize) { self.cursor = ply.min(self.notation.len()); }

    /// Posizione risultante, se la mossa rispetta anche il superko.
    pub fn try_move(&self, mv: Move) -> Option<Position> {
        let next = self.position().apply(mv)?;
        if mv != Move::Pass {
            let key = next.key();
            if self.positions[..=self.cursor].iter().any(|p| p.key() == key) {
                return None;
            }
        }
        Some(next)
    }

    pub fn play(&mut self, mv: Move) -> bool {
        let Some(next) = self.try_move(mv) else { return false };
        self.positions.truncate(self.cursor + 1);
        self.notation.truncate(self.cursor);
        self.notation.push(match mv {
            Move::Play(p) => point_name(p),
            Move::Pass => "passa".into(),
        });
        self.positions.push(next);
        self.cursor += 1;
        true
    }
}

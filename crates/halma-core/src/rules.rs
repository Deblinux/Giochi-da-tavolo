pub const N: usize = 8;
pub const SQUARES: usize = N * N;
pub const TARGET: usize = 10;
const DIRS: [(i32, i32); 8] = [
    (-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1),
];

/// Triangolo in alto a sinistra (partenza del Bianco, obiettivo del Nero).
pub const TOP: [usize; TARGET] = [0, 8, 9, 16, 17, 18, 24, 25, 26, 27];
/// Triangolo in basso a destra (partenza del Nero, obiettivo del Bianco).
pub const BOTTOM: [usize; TARGET] = [63, 54, 55, 45, 46, 47, 36, 37, 38, 39];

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
    pub(crate) cells: [u8; SQUARES],
    pub(crate) turn: Color,
    pub(crate) quiet: u16,
    pub(crate) last: Option<Move>,
}

impl Default for Position {
    fn default() -> Self {
        let mut cells = [0; SQUARES];
        for &sq in &TOP { cells[sq] = 1; }
        for &sq in &BOTTOM { cells[sq] = 2; }
        Position { cells, turn: Color::White, quiet: 0, last: None }
    }
}

/// Distanza di Manhattan minima di ogni casella dal triangolo obiettivo.
pub fn target_distances(white: bool) -> [i32; SQUARES] {
    let goal = if white { BOTTOM } else { TOP };
    let mut out = [0; SQUARES];
    for sq in 0..SQUARES {
        let (r, c) = (sq as i32 / N as i32, sq as i32 % N as i32);
        out[sq] = goal.iter().map(|&t| (r - t as i32 / N as i32).abs() + (c - t as i32 % N as i32).abs()).min().unwrap();
    }
    out
}

fn on_board(r: i32, c: i32) -> bool {
    (0..N as i32).contains(&r) && (0..N as i32).contains(&c)
}

impl Position {
    pub fn turn(&self) -> Color { self.turn }
    pub fn last_move(&self) -> Option<Move> { self.last }
    pub fn piece_at(&self, sq: usize) -> Option<Color> {
        if sq >= SQUARES { return None; }
        match self.cells[sq] { 1 => Some(Color::White), 2 => Some(Color::Black), _ => None }
    }
    pub fn code_at(&self, sq: usize) -> u8 {
        if sq >= SQUARES { 0 } else { self.cells[sq] }
    }
    pub fn scores(&self) -> (usize, usize) {
        (TOP.iter().filter(|&&sq| self.cells[sq] == 2).count(),
         BOTTOM.iter().filter(|&&sq| self.cells[sq] == 1).count())
    }

    fn own(&self, sq: usize) -> bool {
        let c = self.cells[sq];
        (self.turn == Color::White && c == 1) || (self.turn == Color::Black && c == 2)
    }

    /// Destinazioni raggiungibili da `from`: passi adiacenti + catene di salti.
    pub fn destinations(&self, from: usize) -> Vec<usize> {
        let mut out = Vec::new();
        if from >= SQUARES || !self.own(from) { return out; }
        let (fr, fc) = (from as i32 / N as i32, from as i32 % N as i32);
        for (dr, dc) in DIRS {
            let (r, c) = (fr + dr, fc + dc);
            if on_board(r, c) && self.cells[r as usize * N + c as usize] == 0 {
                out.push(r as usize * N + c as usize);
            }
        }
        // BFS sui salti: non si può saltare due volte lo stesso pezzo nella stessa mossa.
        let mut seen = [false; SQUARES];
        let mut queue = vec![(from, 0u64)];
        let mut head = 0;
        while head < queue.len() {
            let (cur, jumped) = queue[head];
            head += 1;
            let (r, c) = (cur as i32 / N as i32, cur as i32 % N as i32);
            for (dr, dc) in DIRS {
                let (mr, mc) = (r + dr, c + dc);
                let (lr, lc) = (r + 2 * dr, c + 2 * dc);
                if !on_board(mr, mc) || !on_board(lr, lc) { continue; }
                let mid = mr as usize * N + mc as usize;
                let land = lr as usize * N + lc as usize;
                if jumped >> mid & 1 != 0 || self.cells[mid] == 0 || self.cells[land] != 0 { continue; }
                if !seen[land] {
                    seen[land] = true;
                    out.push(land);
                }
                queue.push((land, jumped | (1u64 << mid)));
            }
        }
        out
    }

    pub fn legal_moves(&self) -> Vec<Move> {
        if self.outcome().is_some() { return Vec::new(); }
        let mut out = Vec::new();
        for from in 0..SQUARES {
            if self.own(from) {
                out.extend(self.destinations(from).into_iter().map(|to| Move { from, to }));
            }
        }
        out
    }

    pub fn outcome(&self) -> Option<Outcome> {
        // Controlla chi ha appena mosso (`turn` è già passato all'avversario).
        let mover = self.turn.other();
        let mover_code = if mover == Color::White { 1 } else { 2 };
        let mover_goal = if mover == Color::White { BOTTOM } else { TOP };
        if mover_goal.iter().all(|&sq| self.cells[sq] == mover_code) {
            return Some(Outcome::Win(mover));
        }
        if self.quiet >= 200 { return Some(Outcome::Draw); }
        if (0..SQUARES).all(|sq| !self.own(sq) || self.destinations(sq).is_empty()) {
            return Some(Outcome::Win(mover));
        }
        None
    }

    pub fn play(&self, m: Move) -> Option<Position> {
        if m.from >= SQUARES || m.to >= SQUARES || self.outcome().is_some()
            || !self.destinations(m.from).contains(&m.to) { return None; }
        let mut p = *self;
        let piece = p.cells[m.from];
        p.cells[m.to] = piece;
        p.cells[m.from] = 0;
        p.turn = p.turn.other();
        p.quiet = if m.to.abs_diff(m.from) <= N + 1 { p.quiet + 1 } else { 0 };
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

pub const DOTS: usize = 5;
pub const BOXES: usize = DOTS - 1;
pub const BOX_COUNT: usize = BOXES * BOXES;
pub const H_EDGES: usize = DOTS * BOXES;
pub const EDGES: usize = 2 * H_EDGES;

/// Riga 0 = alto, colonna 0 = sinistra.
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

/// Segmento orizzontale tra i punti `(row, col)` e `(row, col + 1)`.
pub fn h_edge(row: usize, col: usize) -> usize { row * BOXES + col }

/// Segmento verticale tra i punti `(row, col)` e `(row + 1, col)`.
pub fn v_edge(row: usize, col: usize) -> usize { H_EDGES + row * DOTS + col }

pub fn box_edges(box_idx: usize) -> [usize; 4] {
    let (r, c) = (box_idx / BOXES, box_idx % BOXES);
    [h_edge(r, c), h_edge(r + 1, c), v_edge(r, c), v_edge(r, c + 1)]
}

fn edge_boxes(edge: usize) -> [Option<usize>; 2] {
    if edge < H_EDGES {
        let (r, c) = (edge / BOXES, edge % BOXES);
        [r.checked_sub(1).map(|i| i * BOXES + c), (r < BOXES).then_some(r * BOXES + c)]
    } else {
        let e = edge - H_EDGES;
        let (r, c) = (e / DOTS, e % DOTS);
        [c.checked_sub(1).map(|i| r * BOXES + i), (c < BOXES).then_some(r * BOXES + c)]
    }
}

pub(crate) fn box_count(edges: u64, box_idx: usize) -> u32 {
    box_edges(box_idx).iter().filter(|&&e| edges >> e & 1 != 0).count() as u32
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    pub(crate) edges: u64,
    pub(crate) edge_owner: [u8; EDGES],
    pub(crate) boxes: [u8; BOX_COUNT],
    pub(crate) white: u8,
    pub(crate) black: u8,
    pub(crate) turn: Color,
    pub(crate) last: Option<usize>,
}

impl Default for Position {
    fn default() -> Self {
        Position {
            edges: 0, edge_owner: [0; EDGES], boxes: [0; BOX_COUNT],
            white: 0, black: 0, turn: Color::White, last: None,
        }
    }
}

impl Position {
    pub fn turn(&self) -> Color { self.turn }
    pub fn scores(&self) -> (u8, u8) { (self.white, self.black) }
    pub fn last_edge(&self) -> Option<usize> { self.last }
    pub fn edge_owner(&self, edge: usize) -> Option<Color> {
        if edge >= EDGES { None } else { decode(self.edge_owner[edge]) }
    }
    pub fn box_owner(&self, row: usize, col: usize) -> Option<Color> {
        if row >= BOXES || col >= BOXES { None } else { decode(self.boxes[row * BOXES + col]) }
    }
    pub fn is_over(&self) -> bool { self.white as usize + self.black as usize == BOX_COUNT }

    pub fn outcome(&self) -> Option<Outcome> {
        if !self.is_over() { return None; }
        match self.white.cmp(&self.black) {
            std::cmp::Ordering::Greater => Some(Outcome::Win(Color::White)),
            std::cmp::Ordering::Less => Some(Outcome::Win(Color::Black)),
            std::cmp::Ordering::Equal => Some(Outcome::Draw),
        }
    }

    /// Chiude uno o due riquadri: mantiene il turno, altrimenti lo passa.
    pub fn play(&self, edge: usize) -> Option<Position> {
        if edge >= EDGES || self.edges >> edge & 1 != 0 || self.is_over() { return None; }
        let mut p = *self;
        p.edges |= 1u64 << edge;
        p.edge_owner[edge] = code(self.turn);
        let mut closed = false;
        for b in edge_boxes(edge).into_iter().flatten() {
            if p.boxes[b] == 0 && box_count(p.edges, b) == 4 {
                p.boxes[b] = code(self.turn);
                if self.turn == Color::White { p.white += 1 } else { p.black += 1 }
                closed = true;
            }
        }
        if !closed { p.turn = self.turn.other(); }
        p.last = Some(edge);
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

fn notation(edge: usize) -> String {
    if edge < H_EDGES {
        format!("H{}{}", edge / BOXES + 1, edge % BOXES + 1)
    } else {
        let e = edge - H_EDGES;
        format!("V{}{}", e / DOTS + 1, e % DOTS + 1)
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
    pub fn last_edge(&self) -> Option<usize> { self.cursor.checked_sub(1).map(|i| self.moves[i]) }
    pub fn goto(&mut self, ply: usize) { self.cursor = ply.min(self.moves.len()); }

    /// Muovendo da una posizione passata si scarta il seguito.
    pub fn play(&mut self, edge: usize) -> bool {
        let Some(next) = self.position().play(edge) else { return false };
        self.positions.truncate(self.cursor + 1);
        self.moves.truncate(self.cursor);
        self.notation.truncate(self.cursor);
        self.positions.push(next);
        self.moves.push(edge);
        self.notation.push(notation(edge));
        self.cursor += 1;
        true
    }

    pub fn outcome(&self) -> Option<Outcome> { self.position().outcome() }
}

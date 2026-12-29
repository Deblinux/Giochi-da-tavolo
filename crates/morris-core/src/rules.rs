/// I 24 punti come (colonna, riga) su una griglia 7×7, riga 0 in basso.
pub const POINTS: [(u8, u8); 24] = [
    (0, 0), (3, 0), (6, 0), (1, 1), (3, 1), (5, 1), (2, 2), (3, 2), (4, 2),
    (0, 3), (1, 3), (2, 3), (4, 3), (5, 3), (6, 3),
    (2, 4), (3, 4), (4, 4), (1, 5), (3, 5), (5, 5), (0, 6), (3, 6), (6, 6),
];

/// Le 16 linee da tre; punti consecutivi di una linea sono adiacenti.
pub const LINES: [[u8; 3]; 16] = [
    [0, 1, 2], [3, 4, 5], [6, 7, 8], [9, 10, 11], [12, 13, 14], [15, 16, 17], [18, 19, 20], [21, 22, 23],
    [0, 9, 21], [3, 10, 18], [6, 11, 15], [1, 4, 7], [16, 19, 22], [8, 12, 17], [5, 13, 20], [2, 14, 23],
];

pub fn point_name(p: u8) -> String {
    let (f, r) = POINTS[p as usize];
    format!("{}{}", (b'a' + f) as char, r + 1)
}

pub(crate) fn mask(line: &[u8; 3]) -> u32 { line.iter().fold(0, |m, &p| m | 1 << p) }

pub(crate) fn neighbors(p: u8) -> u32 {
    let mut n = 0;
    for [a, b, c] in LINES {
        if p == a || p == c { n |= 1 << b; }
        if p == b { n |= 1 << a | 1 << c; }
    }
    n
}

fn in_mill(pieces: u32, p: u8) -> bool {
    LINES.iter().any(|l| l.contains(&p) && pieces & mask(l) == mask(l))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color { White, Black }

impl Color {
    pub fn other(self) -> Color {
        if self == Color::White { Color::Black } else { Color::White }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Move {
    /// `None` durante il piazzamento.
    pub from: Option<u8>,
    pub to: u8,
    /// Pedina avversaria tolta chiudendo un mulino.
    pub remove: Option<u8>,
}

impl Move {
    pub fn notation(&self) -> String {
        let mut s = self.from.map_or(String::new(), |f| point_name(f) + "-");
        s += &point_name(self.to);
        if let Some(r) = self.remove { s += &format!("x{}", point_name(r)); }
        s
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    pub(crate) pieces: [u32; 2],
    pub(crate) hand: [u8; 2],
    side: Color,
    /// Semimosse di movimento senza rimozioni.
    pub(crate) quiet: u32,
}

impl Default for Position {
    fn default() -> Self {
        Position { pieces: [0; 2], hand: [9; 2], side: Color::White, quiet: 0 }
    }
}

impl Position {
    /// Posizione senza pedine in mano (per test).
    pub fn from_points(white: &[&str], black: &[&str], side: Color) -> Position {
        let bits = |names: &[&str]| names.iter().fold(0u32, |m, n| {
            m | 1 << (0..24u8).find(|&p| point_name(p) == *n).expect("punto valido")
        });
        Position { pieces: [bits(white), bits(black)], hand: [0; 2], side, quiet: 0 }
    }

    pub fn side_to_move(&self) -> Color { self.side }
    pub fn in_hand(&self, c: Color) -> u8 { self.hand[c as usize] }
    pub fn on_board(&self, c: Color) -> u32 { self.pieces[c as usize].count_ones() }
    pub fn quiet_plies(&self) -> u32 { self.quiet }

    pub fn piece_at(&self, p: u8) -> Option<Color> {
        if self.pieces[0] >> p & 1 != 0 { Some(Color::White) }
        else if self.pieces[1] >> p & 1 != 0 { Some(Color::Black) }
        else { None }
    }

    /// Può saltare ovunque: tre pedine e nessuna in mano.
    pub fn flying(&self, c: Color) -> bool { self.in_hand(c) == 0 && self.on_board(c) == 3 }

    /// Meno di tre pedine in tutto.
    pub(crate) fn reduced(&self) -> bool { self.on_board(self.side) + (self.in_hand(self.side) as u32) < 3 }

    pub fn key(&self) -> u64 {
        let v = self.pieces[0] as u64 | (self.pieces[1] as u64) << 24;
        v ^ (self.hand[0] as u64) << 48 ^ (self.hand[1] as u64) << 52 ^ (self.side as u64) << 60
    }

    pub fn legal_moves(&self) -> Vec<Move> {
        let mut out = Vec::new();
        if self.reduced() { return out; }
        let us = self.side as usize;
        let own = self.pieces[us];
        let opp = self.pieces[1 - us];
        let empty = !(own | opp) & 0xff_ffff;
        let free: Vec<u8> = (0..24).filter(|&p| opp >> p & 1 != 0 && !in_mill(opp, p)).collect();
        // se sono tutte in un mulino se ne può togliere una qualsiasi
        let removable = if free.is_empty() { (0..24).filter(|&p| opp >> p & 1 != 0).collect() } else { free };
        let mut add = |from: Option<u8>, to: u8| {
            let after = from.map_or(own, |f| own & !(1 << f)) | 1 << to;
            if in_mill(after, to) && !removable.is_empty() {
                out.extend(removable.iter().map(|&r| Move { from, to, remove: Some(r) }));
            } else {
                out.push(Move { from, to, remove: None });
            }
        };
        if self.hand[us] > 0 {
            (0..24).filter(|&p| empty >> p & 1 != 0).for_each(|to| add(None, to));
        } else {
            let fly = self.flying(self.side);
            for from in (0..24).filter(|&p| own >> p & 1 != 0) {
                let targets = if fly { empty } else { neighbors(from) & empty };
                (0..24).filter(|&p| targets >> p & 1 != 0).for_each(|to| add(Some(from), to));
            }
        }
        out
    }

    pub fn make_move(&self, m: Move) -> Position {
        let mut p = *self;
        let us = self.side as usize;
        match m.from {
            Some(f) => p.pieces[us] &= !(1 << f),
            None => p.hand[us] -= 1,
        }
        p.pieces[us] |= 1 << m.to;
        if let Some(r) = m.remove { p.pieces[1 - us] &= !(1 << r); }
        p.quiet = if m.remove.is_some() || m.from.is_none() { 0 } else { p.quiet + 1 };
        p.side = self.side.other();
        p
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome { Win(Color), Repetition, FiftyMoves }

#[derive(Clone)]
pub struct Game {
    positions: Vec<Position>,
    moves: Vec<Move>,
    notation: Vec<String>,
    cursor: usize,
}

impl Default for Game {
    fn default() -> Self { Game::from_position(Position::default()) }
}

impl Game {
    pub fn new() -> Self { Self::default() }
    pub fn from_position(p: Position) -> Self {
        Game { positions: vec![p], moves: Vec::new(), notation: Vec::new(), cursor: 0 }
    }
    pub fn position(&self) -> &Position { &self.positions[self.cursor] }
    pub fn cursor(&self) -> usize { self.cursor }
    pub fn history(&self) -> &[String] { &self.notation }
    pub fn last_move(&self) -> Option<Move> { self.cursor.checked_sub(1).map(|i| self.moves[i]) }
    pub fn keys(&self) -> Vec<u64> { self.positions[..=self.cursor].iter().map(Position::key).collect() }
    pub fn goto(&mut self, ply: usize) { self.cursor = ply.min(self.moves.len()); }

    /// Muovendo da una posizione passata si scarta il seguito.
    pub fn play(&mut self, m: Move) -> bool {
        if self.outcome().is_some() || !self.position().legal_moves().contains(&m) { return false; }
        let next = self.position().make_move(m);
        self.positions.truncate(self.cursor + 1);
        self.moves.truncate(self.cursor);
        self.notation.truncate(self.cursor);
        self.positions.push(next);
        self.moves.push(m);
        self.notation.push(m.notation());
        self.cursor += 1;
        true
    }

    pub fn outcome(&self) -> Option<Outcome> {
        let p = self.position();
        if p.legal_moves().is_empty() { return Some(Outcome::Win(p.side_to_move().other())); }
        if p.quiet_plies() >= 100 { return Some(Outcome::FiftyMoves); }
        let key = p.key();
        if self.keys().iter().filter(|&&k| k == key).count() >= 3 { return Some(Outcome::Repetition); }
        None
    }
}

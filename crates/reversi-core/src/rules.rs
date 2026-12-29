#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color { Black, White }

impl Color {
    pub fn other(self) -> Color {
        match self { Color::White => Color::Black, Color::Black => Color::White }
    }
}

pub fn square_name(sq: u8) -> String {
    format!("{}{}", (b'a' + sq % 8) as char, sq / 8 + 1)
}

const NOT_A: u64 = 0xfefe_fefe_fefe_fefe;
const NOT_H: u64 = 0x7f7f_7f7f_7f7f_7f7f;

/// Sposta tutti i bit di un passo nella direzione `dir` (0..8), senza uscire dai bordi.
fn shift(b: u64, dir: usize) -> u64 {
    match dir {
        0 => (b << 1) & NOT_A,
        1 => (b >> 1) & NOT_H,
        2 => b << 8,
        3 => b >> 8,
        4 => (b << 9) & NOT_A,
        5 => (b << 7) & NOT_H,
        6 => (b >> 7) & NOT_A,
        _ => (b >> 9) & NOT_H,
    }
}

fn mobility_mask(own: u64, opp: u64) -> u64 {
    let empty = !(own | opp);
    let mut moves = 0;
    for dir in 0..8 {
        let mut run = shift(own, dir) & opp;
        for _ in 0..5 { run |= shift(run, dir) & opp; }
        moves |= shift(run, dir) & empty;
    }
    moves
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    pub(crate) black: u64,
    pub(crate) white: u64,
    side: Color,
}

impl Default for Position {
    fn default() -> Self {
        // d4, e5 bianche; e4, d5 nere. Inizia il Nero.
        Position { black: 1 << 28 | 1 << 35, white: 1 << 27 | 1 << 36, side: Color::Black }
    }
}

impl Position {
    /// Otto righe dall'alto: 'B' nero, 'W' bianco, altro = vuoto.
    pub fn from_rows(rows: [&str; 8], side: Color) -> Position {
        let (mut black, mut white) = (0, 0);
        for (r, row) in rows.iter().enumerate() {
            for (c, ch) in row.chars().take(8).enumerate() {
                match ch {
                    'B' => black |= 1u64 << (r * 8 + c),
                    'W' => white |= 1u64 << (r * 8 + c),
                    _ => {}
                }
            }
        }
        Position { black, white, side }
    }

    pub fn side_to_move(&self) -> Color { self.side }

    pub fn disc_at(&self, sq: u8) -> Option<Color> {
        if self.black >> sq & 1 != 0 { Some(Color::Black) }
        else if self.white >> sq & 1 != 0 { Some(Color::White) }
        else { None }
    }

    pub fn count(&self, color: Color) -> u32 {
        match color { Color::Black => self.black, Color::White => self.white }.count_ones()
    }

    pub(crate) fn own_opp(&self) -> (u64, u64) {
        match self.side {
            Color::Black => (self.black, self.white),
            Color::White => (self.white, self.black),
        }
    }

    pub fn legal_mask(&self) -> u64 {
        let (own, opp) = self.own_opp();
        mobility_mask(own, opp)
    }

    pub(crate) fn opponent_mobility(&self) -> u64 {
        let (own, opp) = self.own_opp();
        mobility_mask(opp, own)
    }

    pub fn legal_moves(&self) -> Vec<u8> {
        let mask = self.legal_mask();
        (0..64u8).filter(|&s| mask >> s & 1 != 0).collect()
    }

    /// Pedine che si ribalterebbero giocando in `sq` (0 = mossa illegale).
    pub fn flips(&self, sq: u8) -> u64 {
        let (own, opp) = self.own_opp();
        let start = 1u64 << sq;
        if (own | opp) & start != 0 { return 0; }
        let mut all = 0;
        for dir in 0..8 {
            let mut run = 0;
            let mut x = shift(start, dir);
            while x & opp != 0 {
                run |= x;
                x = shift(x, dir);
            }
            if x & own != 0 { all |= run; }
        }
        all
    }

    pub fn play(&self, sq: u8) -> Option<Position> {
        if sq >= 64 { return None; }
        let flips = self.flips(sq);
        if flips == 0 { return None; }
        let (own, opp) = self.own_opp();
        let (own, opp) = (own | flips | 1 << sq, opp & !flips);
        let (black, white) = if self.side == Color::Black { (own, opp) } else { (opp, own) };
        Some(Position { black, white, side: self.side.other() })
    }

    pub fn pass(&self) -> Position { Position { side: self.side.other(), ..*self } }

    /// Nessuno dei due può muovere (comprende il tavoliere pieno).
    pub fn is_over(&self) -> bool {
        self.legal_mask() == 0 && self.opponent_mobility() == 0
    }

    /// Chi ha il tratto non può muovere ma l'altro sì.
    pub fn must_pass(&self) -> bool {
        self.legal_mask() == 0 && self.opponent_mobility() != 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Win { winner: Color, black: u32, white: u32 },
    Draw(u32),
}

/// Cronologia. Il passaggio del turno è una semimossa registrata automaticamente
/// e il cursore non si ferma mai "in mezzo" a un passaggio.
#[derive(Clone)]
pub struct Game {
    positions: Vec<Position>,
    moves: Vec<Option<u8>>,
    notation: Vec<String>,
    cursor: usize,
}

impl Default for Game {
    fn default() -> Self { Game::from_position(Position::default()) }
}

impl Game {
    pub fn new() -> Self { Self::default() }

    pub fn from_position(p: Position) -> Self {
        let p = if p.must_pass() { p.pass() } else { p };
        Game { positions: vec![p], moves: Vec::new(), notation: Vec::new(), cursor: 0 }
    }

    pub fn position(&self) -> &Position { &self.positions[self.cursor] }
    pub fn start_position(&self) -> &Position { &self.positions[0] }
    pub fn cursor(&self) -> usize { self.cursor }
    pub fn len(&self) -> usize { self.moves.len() }
    pub fn is_empty(&self) -> bool { self.moves.is_empty() }
    pub fn history(&self) -> &[String] { &self.notation }

    /// Ultima casella giocata (saltando i passaggi).
    pub fn last_square(&self) -> Option<u8> {
        self.moves[..self.cursor].iter().rev().find_map(|&m| m)
    }

    pub fn last_was_pass(&self) -> bool {
        self.cursor > 0 && self.moves[self.cursor - 1].is_none()
    }

    pub fn goto(&mut self, ply: usize) {
        let mut target = ply.min(self.moves.len());
        // una posizione seguita da un passaggio non è selezionabile
        if self.moves.get(target) == Some(&None) {
            if target < self.cursor { target -= 1 } else { target += 1 }
        }
        self.cursor = target;
    }

    pub fn play(&mut self, sq: u8) -> bool {
        let Some(next) = self.position().play(sq) else { return false };
        self.positions.truncate(self.cursor + 1);
        self.moves.truncate(self.cursor);
        self.notation.truncate(self.cursor);
        self.positions.push(next);
        self.moves.push(Some(sq));
        self.notation.push(square_name(sq));
        if next.must_pass() {
            self.positions.push(next.pass());
            self.moves.push(None);
            self.notation.push("passa".into());
        }
        self.cursor = self.moves.len();
        true
    }

    pub fn outcome(&self) -> Option<Outcome> {
        let p = self.position();
        if !p.is_over() { return None; }
        let (black, white) = (p.count(Color::Black), p.count(Color::White));
        Some(match black.cmp(&white) {
            std::cmp::Ordering::Equal => Outcome::Draw(black),
            std::cmp::Ordering::Greater => Outcome::Win { winner: Color::Black, black, white },
            std::cmp::Ordering::Less => Outcome::Win { winner: Color::White, black, white },
        })
    }
}

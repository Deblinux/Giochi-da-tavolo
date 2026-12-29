#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color { White, Black }

impl Color {
    pub fn other(self) -> Color {
        match self { Color::White => Color::Black, Color::Black => Color::White }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece { pub color: Color, pub king: bool }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Move {
    /// Caselle toccate, partenza compresa.
    pub path: Vec<u8>,
    /// Caselle dei pezzi presi, nell'ordine di presa.
    pub captures: Vec<u8>,
}

impl Move {
    pub fn from(&self) -> u8 { self.path[0] }
    pub fn to(&self) -> u8 { *self.path.last().expect("percorso non vuoto") }
    pub fn notation(&self) -> String {
        let sep = if self.captures.is_empty() { "-" } else { "x" };
        self.path.iter().map(|&s| square_name(s)).collect::<Vec<_>>().join(sep)
    }
}

pub fn square_name(sq: u8) -> String {
    format!("{}{}", (b'a' + sq % 8) as char, sq / 8 + 1)
}

fn offset(sq: u8, df: i8, dr: i8) -> Option<u8> {
    let f = (sq % 8) as i8 + df;
    let r = (sq / 8) as i8 + dr;
    ((0..8).contains(&f) && (0..8).contains(&r)).then(|| (r * 8 + f) as u8)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    board: [Option<Piece>; 64],
    side: Color,
    /// Semimosse senza prese né mosse di pedina.
    quiet: u32,
}

impl Default for Position {
    fn default() -> Self {
        let mut board = [None; 64];
        for sq in 0..64usize {
            if (sq % 8 + sq / 8) % 2 == 1 {
                let color = match sq / 8 { 0..=2 => Color::White, 5..=7 => Color::Black, _ => continue };
                board[sq] = Some(Piece { color, king: false });
            }
        }
        Position { board, side: Color::White, quiet: 0 }
    }
}

impl Position {
    /// Posizione arbitraria (per test e analisi).
    pub fn from_pieces(pieces: &[(&str, Color, bool)], side: Color) -> Position {
        let mut board = [None; 64];
        for &(name, color, king) in pieces {
            let b = name.as_bytes();
            board[((b[1] - b'1') * 8 + (b[0] - b'a')) as usize] = Some(Piece { color, king });
        }
        Position { board, side, quiet: 0 }
    }

    pub fn piece_at(&self, sq: u8) -> Option<Piece> { self.board[sq as usize] }
    pub fn side_to_move(&self) -> Color { self.side }
    pub fn quiet_plies(&self) -> u32 { self.quiet }

    pub fn key(&self) -> u64 {
        // FNV-1a
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let cells = self.board.iter().map(|p| p.map_or(0, |p| 1 + p.color as u64 * 2 + p.king as u64));
        for v in cells.chain([self.side as u64]) {
            h = (h ^ v).wrapping_mul(0x0100_0000_01b3);
        }
        h
    }

    fn directions(piece: Piece) -> &'static [(i8, i8)] {
        match (piece.king, piece.color) {
            (true, _) => &[(1, 1), (-1, 1), (1, -1), (-1, -1)],
            (false, Color::White) => &[(1, 1), (-1, 1)],
            (false, Color::Black) => &[(1, -1), (-1, -1)],
        }
    }

    fn promotes(piece: Piece, sq: u8) -> bool {
        !piece.king && sq / 8 == if piece.color == Color::White { 7 } else { 0 }
    }

    fn extend(&self, piece: Piece, path: &mut Vec<u8>, taken: &mut Vec<u8>, out: &mut Vec<Move>) {
        let sq = *path.last().expect("percorso non vuoto");
        let mut extended = false;
        // la pedina che arriva in fondo si ferma
        let stopped = path.len() > 1 && Self::promotes(piece, sq);
        if !stopped {
            for &(df, dr) in Self::directions(piece) {
                let Some(mid) = offset(sq, df, dr) else { continue };
                let Some(to) = offset(mid, df, dr) else { continue };
                let Some(victim) = self.board[mid as usize] else { continue };
                // la pedina non può prendere la dama; nessun pezzo si prende due volte
                if victim.color == piece.color || (victim.king && !piece.king) || taken.contains(&mid) { continue; }
                // la casa di partenza è libera, i pezzi già presi restano fino a fine mossa
                if self.board[to as usize].is_some() && to != path[0] { continue; }
                path.push(to);
                taken.push(mid);
                self.extend(piece, path, taken, out);
                path.pop();
                taken.pop();
                extended = true;
            }
        }
        if !extended && !taken.is_empty() {
            out.push(Move { path: path.clone(), captures: taken.clone() });
        }
    }

    /// Mosse legali secondo la dama italiana: la presa è obbligatoria e, in ordine,
    /// vale: più pezzi, con la dama, più dame, la dama incontrata prima.
    pub fn legal_moves(&self) -> Vec<Move> {
        let mine = (0..64u8).filter_map(|sq| self.board[sq as usize].filter(|p| p.color == self.side).map(|p| (sq, p)));
        let mut captures = Vec::new();
        for (sq, piece) in mine.clone() {
            self.extend(piece, &mut vec![sq], &mut Vec::new(), &mut captures);
        }
        if !captures.is_empty() {
            let king = |s: u8| self.board[s as usize].is_some_and(|p| p.king);
            let rank = |m: &Move| {
                let kings: Vec<bool> = m.captures.iter().map(|&s| king(s)).collect();
                (m.captures.len(), king(m.from()), kings.iter().filter(|&&k| k).count(), kings)
            };
            let best = captures.iter().map(rank).max().expect("non vuoto");
            captures.retain(|m| rank(m) == best);
            return captures;
        }
        let mut moves = Vec::new();
        for (sq, piece) in mine {
            for &(df, dr) in Self::directions(piece) {
                if let Some(to) = offset(sq, df, dr) {
                    if self.board[to as usize].is_none() {
                        moves.push(Move { path: vec![sq, to], captures: Vec::new() });
                    }
                }
            }
        }
        moves
    }

    pub fn make_move(&self, m: &Move) -> Position {
        let mut p = *self;
        let mut piece = p.board[m.from() as usize].take().expect("casa di partenza occupata");
        p.quiet = if piece.king && m.captures.is_empty() { p.quiet + 1 } else { 0 };
        for &c in &m.captures { p.board[c as usize] = None; }
        if Self::promotes(piece, m.to()) { piece.king = true; }
        p.board[m.to() as usize] = Some(piece);
        p.side = p.side.other();
        p
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome { Win(Color), Repetition, FortyMoves }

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
    pub fn start_position(&self) -> &Position { &self.positions[0] }
    pub fn cursor(&self) -> usize { self.cursor }
    pub fn len(&self) -> usize { self.moves.len() }
    pub fn is_empty(&self) -> bool { self.moves.is_empty() }
    pub fn history(&self) -> &[String] { &self.notation }
    pub fn last_move(&self) -> Option<&Move> { self.cursor.checked_sub(1).map(|i| &self.moves[i]) }
    pub fn keys(&self) -> Vec<u64> { self.positions[..=self.cursor].iter().map(Position::key).collect() }
    pub fn goto(&mut self, ply: usize) { self.cursor = ply.min(self.moves.len()); }

    /// Muovendo da una posizione passata si scarta il seguito.
    pub fn play(&mut self, m: &Move) -> bool {
        if self.outcome().is_some() || !self.position().legal_moves().contains(m) { return false; }
        let next = self.position().make_move(m);
        self.positions.truncate(self.cursor + 1);
        self.moves.truncate(self.cursor);
        self.notation.truncate(self.cursor);
        self.positions.push(next);
        self.moves.push(m.clone());
        self.notation.push(m.notation());
        self.cursor += 1;
        true
    }

    pub fn outcome(&self) -> Option<Outcome> {
        let p = self.position();
        if p.legal_moves().is_empty() { return Some(Outcome::Win(p.side_to_move().other())); }
        if p.quiet_plies() >= 80 { return Some(Outcome::FortyMoves); }
        let key = p.key();
        if self.keys().iter().filter(|&&k| k == key).count() >= 3 { return Some(Outcome::Repetition); }
        None
    }
}

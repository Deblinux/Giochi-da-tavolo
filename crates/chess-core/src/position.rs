pub const START_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color { White, Black }

impl Color {
    pub fn other(self) -> Color {
        match self { Color::White => Color::Black, Color::Black => Color::White }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind { Pawn, Knight, Bishop, Rook, Queen, King }

impl Kind {
    pub fn letter(self) -> char {
        match self { Kind::Pawn => 'P', Kind::Knight => 'N', Kind::Bishop => 'B', Kind::Rook => 'R', Kind::Queen => 'Q', Kind::King => 'K' }
    }
    pub fn from_letter(c: char) -> Option<Kind> {
        Some(match c.to_ascii_uppercase() {
            'P' => Kind::Pawn, 'N' => Kind::Knight, 'B' => Kind::Bishop,
            'R' => Kind::Rook, 'Q' => Kind::Queen, 'K' => Kind::King,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece { pub color: Color, pub kind: Kind }

/// Caselle numerate 0 = a1, 7 = h1, 63 = h8.
pub fn square_name(sq: u8) -> String {
    format!("{}{}", (b'a' + sq % 8) as char, sq / 8 + 1)
}

pub fn parse_square(s: &str) -> Option<u8> {
    match s.as_bytes() {
        [f @ b'a'..=b'h', r @ b'1'..=b'8'] => Some((r - b'1') * 8 + (f - b'a')),
        _ => None,
    }
}

// Diritti di arrocco
pub(crate) const WK: u8 = 1;
pub(crate) const WQ: u8 = 2;
pub(crate) const BK: u8 = 4;
pub(crate) const BQ: u8 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    pub(crate) board: [Option<Piece>; 64],
    pub(crate) side: Color,
    pub(crate) castling: u8,
    pub(crate) ep: Option<u8>,
    pub(crate) halfmove: u32,
    pub(crate) fullmove: u32,
}

impl Default for Position {
    fn default() -> Self { Position::from_fen(START_FEN).expect("FEN iniziale valida") }
}

/// splitmix64: genera le chiavi Zobrist senza tabelle né dipendenze.
fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

impl Position {
    pub fn piece_at(&self, sq: u8) -> Option<Piece> { self.board[sq as usize] }
    pub fn side_to_move(&self) -> Color { self.side }
    pub fn halfmove_clock(&self) -> u32 { self.halfmove }
    pub fn fullmove_number(&self) -> u32 { self.fullmove }
    pub fn en_passant(&self) -> Option<u8> { self.ep }

    /// Chiave della posizione: pezzi, turno, arrocchi ed en passant (per la ripetizione).
    pub fn key(&self) -> u64 {
        let mut k = 0;
        for (sq, p) in self.board.iter().enumerate() {
            if let Some(p) = p {
                k ^= mix((p.color as u64 * 6 + p.kind as u64) * 64 + sq as u64);
            }
        }
        if self.side == Color::Black { k ^= mix(1000); }
        k ^= mix(1100 + self.castling as u64);
        if let Some(e) = self.ep { k ^= mix(1200 + e as u64); }
        k
    }

    pub fn king_square(&self, color: Color) -> u8 {
        let king = Some(Piece { color, kind: Kind::King });
        self.board.iter().position(|&p| p == king).expect("re presente") as u8
    }

    pub fn from_fen(fen: &str) -> Result<Position, String> {
        let parts: Vec<&str> = fen.split_whitespace().collect();
        if parts.len() < 4 || parts.len() > 6 {
            return Err("FEN: servono da 4 a 6 campi".into());
        }
        let mut board = [None; 64];
        let ranks: Vec<&str> = parts[0].split('/').collect();
        if ranks.len() != 8 { return Err("FEN: servono 8 traverse".into()); }
        for (i, row) in ranks.iter().enumerate() {
            let rank = 7 - i;
            let mut file = 0usize;
            for c in row.chars() {
                if let Some(n) = c.to_digit(10) {
                    file += n as usize;
                } else {
                    let kind = Kind::from_letter(c).ok_or_else(|| format!("FEN: pezzo sconosciuto '{c}'"))?;
                    let color = if c.is_ascii_uppercase() { Color::White } else { Color::Black };
                    if file >= 8 { return Err("FEN: traversa troppo lunga".into()); }
                    if kind == Kind::Pawn && (rank == 0 || rank == 7) {
                        return Err("FEN: pedone in prima o ultima traversa".into());
                    }
                    board[rank * 8 + file] = Some(Piece { color, kind });
                    file += 1;
                }
                if file > 8 { return Err("FEN: traversa troppo lunga".into()); }
            }
            if file != 8 { return Err("FEN: traversa incompleta".into()); }
        }
        for color in [Color::White, Color::Black] {
            let kings = board.iter().filter(|&&p| p == Some(Piece { color, kind: Kind::King })).count();
            if kings != 1 { return Err("FEN: serve esattamente un re per colore".into()); }
        }
        let side = match parts[1] {
            "w" => Color::White,
            "b" => Color::Black,
            _ => return Err("FEN: turno non valido".into()),
        };
        // Si accettano solo i diritti compatibili con re e torri sulle case di partenza
        let has = |sq: usize, color, kind| board[sq] == Some(Piece { color, kind });
        let mut castling = 0;
        for c in parts[2].chars() {
            let (bit, k, r, col) = match c {
                'K' => (WK, 4, 7, Color::White),
                'Q' => (WQ, 4, 0, Color::White),
                'k' => (BK, 60, 63, Color::Black),
                'q' => (BQ, 60, 56, Color::Black),
                '-' => continue,
                _ => return Err("FEN: arrocco non valido".into()),
            };
            if has(k, col, Kind::King) && has(r, col, Kind::Rook) { castling |= bit; }
        }
        let number = |i: usize, default: u32| -> Result<u32, String> {
            parts.get(i).map_or(Ok(default), |s| s.parse().map_err(|_| "FEN: contatore non valido".to_string()))
        };
        let mut pos = Position { board, side, castling, ep: None, halfmove: number(4, 0)?, fullmove: number(5, 1)?.max(1) };
        if pos.is_attacked(pos.king_square(side.other()), side) {
            return Err("FEN: il re di chi ha appena mosso è sotto scacco".into());
        }
        if parts[3] != "-" {
            let e = parse_square(parts[3]).ok_or("FEN: casella en passant non valida")?;
            pos.set_en_passant(e);
        }
        Ok(pos)
    }

    pub fn to_fen(&self) -> String {
        let mut s = String::new();
        for rank in (0..8).rev() {
            let mut empty = 0;
            for file in 0..8 {
                match self.board[rank * 8 + file] {
                    Some(p) => {
                        if empty > 0 { s += &empty.to_string(); empty = 0; }
                        let c = p.kind.letter();
                        s.push(if p.color == Color::White { c } else { c.to_ascii_lowercase() });
                    }
                    None => empty += 1,
                }
            }
            if empty > 0 { s += &empty.to_string(); }
            if rank > 0 { s.push('/'); }
        }
        let mut castle: String = [(WK, 'K'), (WQ, 'Q'), (BK, 'k'), (BQ, 'q')]
            .iter().filter(|(b, _)| self.castling & b != 0).map(|x| x.1).collect();
        if castle.is_empty() { castle.push('-'); }
        format!("{s} {} {castle} {} {} {}",
            if self.side == Color::White { "w" } else { "b" },
            self.ep.map_or("-".into(), square_name), self.halfmove, self.fullmove)
    }
}

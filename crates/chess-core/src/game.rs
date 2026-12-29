use crate::{Color, Move, Position, START_FEN};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Checkmate { winner: Color },
    Stalemate,
    Repetition,
    FiftyMoves,
    InsufficientMaterial,
}

impl Outcome {
    pub fn pgn_result(self) -> &'static str {
        match self {
            Outcome::Checkmate { winner: Color::White } => "1-0",
            Outcome::Checkmate { winner: Color::Black } => "0-1",
            _ => "1/2-1/2",
        }
    }
    pub fn describe(self) -> &'static str {
        match self {
            Outcome::Checkmate { winner: Color::White } => "Scacco matto: vince il Bianco",
            Outcome::Checkmate { winner: Color::Black } => "Scacco matto: vince il Nero",
            Outcome::Stalemate => "Patta per stallo",
            Outcome::Repetition => "Patta per triplice ripetizione",
            Outcome::FiftyMoves => "Patta per la regola delle 50 mosse",
            Outcome::InsufficientMaterial => "Patta per materiale insufficiente",
        }
    }
}

/// Partita con cronologia: `cursor` indica la posizione visualizzata.
#[derive(Clone)]
pub struct Game {
    positions: Vec<Position>,
    moves: Vec<Move>,
    san: Vec<String>,
    cursor: usize,
}

impl Default for Game {
    fn default() -> Self { Game::from_position(Position::default()) }
}

impl Game {
    pub fn new() -> Self { Self::default() }

    pub fn from_position(p: Position) -> Self {
        Game { positions: vec![p], moves: Vec::new(), san: Vec::new(), cursor: 0 }
    }

    pub fn from_fen(fen: &str) -> Result<Self, String> {
        Position::from_fen(fen).map(Self::from_position)
    }

    pub fn position(&self) -> &Position { &self.positions[self.cursor] }
    pub fn start_position(&self) -> &Position { &self.positions[0] }
    pub fn cursor(&self) -> usize { self.cursor }
    pub fn len(&self) -> usize { self.moves.len() }
    pub fn is_empty(&self) -> bool { self.moves.is_empty() }
    pub fn at_end(&self) -> bool { self.cursor == self.moves.len() }
    pub fn san_history(&self) -> &[String] { &self.san }
    /// Mosse giocate fino alla posizione visualizzata.
    pub fn played_moves(&self) -> &[Move] { &self.moves[..self.cursor] }
    pub fn last_move(&self) -> Option<Move> { self.cursor.checked_sub(1).map(|i| self.moves[i]) }

    /// Chiavi delle posizioni fino a quella visualizzata.
    pub fn keys(&self) -> Vec<u64> {
        self.positions[..=self.cursor].iter().map(Position::key).collect()
    }

    /// Esegue una mossa legale; se si era tornati indietro, scarta il seguito.
    /// Restituisce false se la mossa è illegale o la partita è finita.
    pub fn play(&mut self, m: Move) -> bool {
        if self.outcome().is_some() || !self.position().legal_moves().contains(&m) { return false; }
        let pos = *self.position();
        self.positions.truncate(self.cursor + 1);
        self.moves.truncate(self.cursor);
        self.san.truncate(self.cursor);
        self.san.push(pos.san(m));
        self.positions.push(pos.make_move(m));
        self.moves.push(m);
        self.cursor += 1;
        true
    }

    pub fn play_str(&mut self, text: &str) -> bool {
        self.position().parse_move(text).is_some_and(|m| self.play(m))
    }

    pub fn goto(&mut self, ply: usize) { self.cursor = ply.min(self.moves.len()); }
    pub fn undo(&mut self) { self.goto(self.cursor.saturating_sub(1)); }
    pub fn redo(&mut self) { self.goto(self.cursor + 1); }

    pub fn outcome(&self) -> Option<Outcome> {
        let p = self.position();
        if p.legal_moves().is_empty() {
            return Some(if p.in_check() {
                Outcome::Checkmate { winner: p.side_to_move().other() }
            } else {
                Outcome::Stalemate
            });
        }
        if p.insufficient_material() { return Some(Outcome::InsufficientMaterial); }
        if p.halfmove_clock() >= 100 { return Some(Outcome::FiftyMoves); }
        let key = p.key();
        if self.keys().iter().filter(|&&k| k == key).count() >= 3 { return Some(Outcome::Repetition); }
        None
    }

    /// PGN dell'intera linea (anche oltre il cursore).
    pub fn to_pgn(&self) -> String {
        let mut end = self.clone();
        end.goto(end.len());
        let result = end.outcome().map_or("*", Outcome::pgn_result);
        let mut s = String::new();
        for (k, v) in [("Event", "Partita locale"), ("Site", "?"), ("Date", "????.??.??"), ("Round", "-"),
            ("White", "Bianco"), ("Black", "Nero"), ("Result", result)] {
            s += &format!("[{k} \"{v}\"]\n");
        }
        let start = self.start_position();
        if start.to_fen() != START_FEN {
            s += &format!("[SetUp \"1\"]\n[FEN \"{}\"]\n", start.to_fen());
        }
        s.push('\n');
        let mut line = 0;
        let mut tokens = Vec::new();
        for (i, san) in self.san.iter().enumerate() {
            let p = &self.positions[i];
            if p.side_to_move() == Color::White { tokens.push(format!("{}.", p.fullmove_number())); }
            else if i == 0 { tokens.push(format!("{}...", p.fullmove_number())); }
            tokens.push(san.clone());
        }
        tokens.push(result.into());
        for t in tokens {
            if line + t.len() > 79 { s.push('\n'); line = 0; }
            else if line > 0 { s.push(' '); line += 1; }
            line += t.len();
            s += &t;
        }
        s.push('\n');
        s
    }

    /// Importa la prima partita di un testo PGN (commenti e varianti ignorati).
    pub fn from_pgn(text: &str) -> Result<Game, String> {
        let mut fen = None;
        let mut body = String::new();
        let mut in_comment = false;
        let mut depth = 0u32;
        for line in text.trim_start_matches('\u{feff}').lines() {
            let t = line.trim();
            if !in_comment && depth == 0 && t.starts_with('[') {
                if !body.trim().is_empty() { break; }
                if let Some(v) = t.strip_prefix("[FEN ") {
                    fen = Some(v.trim_end_matches(']').trim().trim_matches('"').to_string());
                }
                continue;
            }
            if t.starts_with('%') { continue; }
            for c in line.chars() {
                match c {
                    '}' if in_comment => in_comment = false,
                    _ if in_comment => {}
                    '{' => in_comment = true,
                    ';' => break,
                    '(' => depth += 1,
                    ')' => depth = depth.saturating_sub(1),
                    _ if depth == 0 => body.push(c),
                    _ => {}
                }
            }
            body.push(' ');
        }
        let mut game = match fen {
            Some(f) => Game::from_fen(&f)?,
            None => Game::new(),
        };
        for token in body.split_whitespace() {
            if matches!(token, "1-0" | "0-1" | "1/2-1/2" | "*") { break; }
            if token.starts_with('$') { continue; }
            // "12.e4" oppure "12..." -> si toglie il numero di mossa
            let san = if token.starts_with("0-0") {
                token
            } else {
                token.trim_start_matches(|c: char| c.is_ascii_digit()).trim_start_matches('.')
            };
            if san.is_empty() || san.chars().all(|c| matches!(c, '!' | '?')) { continue; }
            if !game.play_str(san) { return Err(format!("PGN: mossa non valida '{token}'")); }
        }
        Ok(game)
    }
}

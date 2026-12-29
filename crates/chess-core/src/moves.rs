use crate::position::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Move {
    pub from: u8,
    pub to: u8,
    pub promotion: Option<Kind>,
}

impl Move {
    /// Notazione coordinata, es. "e2e4" o "e7e8q".
    pub fn uci(&self) -> String {
        let mut s = square_name(self.from) + &square_name(self.to);
        if let Some(k) = self.promotion { s.push(k.letter().to_ascii_lowercase()); }
        s
    }
}

const KNIGHT: [(i8, i8); 8] = [(1, 2), (2, 1), (2, -1), (1, -2), (-1, -2), (-2, -1), (-2, 1), (-1, 2)];
const KING: [(i8, i8); 8] = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];
const DIAGONAL: [(i8, i8); 4] = [(1, 1), (-1, 1), (-1, -1), (1, -1)];
const STRAIGHT: [(i8, i8); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

fn offset(sq: u8, df: i8, dr: i8) -> Option<u8> {
    let f = (sq % 8) as i8 + df;
    let r = (sq / 8) as i8 + dr;
    ((0..8).contains(&f) && (0..8).contains(&r)).then(|| (r * 8 + f) as u8)
}

fn forward(color: Color) -> i8 {
    if color == Color::White { 1 } else { -1 }
}

impl Position {
    /// Vero se `sq` è attaccata da un pezzo di colore `by`.
    pub fn is_attacked(&self, sq: u8, by: Color) -> bool {
        let is = |s: Option<u8>, kind| s.is_some_and(|s| self.board[s as usize] == Some(Piece { color: by, kind }));
        let dr = -forward(by);
        if is(offset(sq, -1, dr), Kind::Pawn) || is(offset(sq, 1, dr), Kind::Pawn) { return true; }
        if KNIGHT.iter().any(|&(f, r)| is(offset(sq, f, r), Kind::Knight)) { return true; }
        if KING.iter().any(|&(f, r)| is(offset(sq, f, r), Kind::King)) { return true; }
        for (dirs, slider) in [(DIAGONAL, Kind::Bishop), (STRAIGHT, Kind::Rook)] {
            for (f, r) in dirs {
                let mut s = sq;
                while let Some(n) = offset(s, f, r) {
                    if let Some(p) = self.board[n as usize] {
                        if p.color == by && (p.kind == slider || p.kind == Kind::Queen) { return true; }
                        break;
                    }
                    s = n;
                }
            }
        }
        false
    }

    pub fn in_check(&self) -> bool {
        self.is_attacked(self.king_square(self.side), self.side.other())
    }

    fn pseudo_moves(&self, out: &mut Vec<Move>) {
        for from in 0..64u8 {
            let Some(p) = self.board[from as usize] else { continue };
            if p.color != self.side { continue; }
            match p.kind {
                Kind::Pawn => self.pawn_moves(from, out),
                Kind::Knight => self.step_moves(from, &KNIGHT, out),
                Kind::King => { self.step_moves(from, &KING, out); self.castle_moves(from, out); }
                Kind::Bishop => self.slide_moves(from, &DIAGONAL, out),
                Kind::Rook => self.slide_moves(from, &STRAIGHT, out),
                Kind::Queen => { self.slide_moves(from, &DIAGONAL, out); self.slide_moves(from, &STRAIGHT, out); }
            }
        }
    }

    fn own(&self, sq: u8) -> bool {
        self.board[sq as usize].is_some_and(|p| p.color == self.side)
    }

    fn step_moves(&self, from: u8, dirs: &[(i8, i8)], out: &mut Vec<Move>) {
        for &(f, r) in dirs {
            if let Some(to) = offset(from, f, r) {
                if !self.own(to) { out.push(Move { from, to, promotion: None }); }
            }
        }
    }

    fn slide_moves(&self, from: u8, dirs: &[(i8, i8)], out: &mut Vec<Move>) {
        for &(f, r) in dirs {
            let mut s = from;
            while let Some(to) = offset(s, f, r) {
                if self.own(to) { break; }
                out.push(Move { from, to, promotion: None });
                if self.board[to as usize].is_some() { break; }
                s = to;
            }
        }
    }

    fn pawn_moves(&self, from: u8, out: &mut Vec<Move>) {
        let d = forward(self.side);
        let mut push = |to: u8| {
            if to / 8 == 0 || to / 8 == 7 {
                for k in [Kind::Queen, Kind::Rook, Kind::Bishop, Kind::Knight] {
                    out.push(Move { from, to, promotion: Some(k) });
                }
            } else {
                out.push(Move { from, to, promotion: None });
            }
        };
        if let Some(one) = offset(from, 0, d) {
            if self.board[one as usize].is_none() {
                push(one);
                let start = if self.side == Color::White { 1 } else { 6 };
                if from / 8 == start {
                    if let Some(two) = offset(one, 0, d) {
                        if self.board[two as usize].is_none() { push(two); }
                    }
                }
            }
        }
        for f in [-1, 1] {
            if let Some(to) = offset(from, f, d) {
                if self.board[to as usize].is_some_and(|p| p.color != self.side) || self.ep == Some(to) {
                    push(to);
                }
            }
        }
    }

    fn castle_moves(&self, from: u8, out: &mut Vec<Move>) {
        let (short, long, home) = match self.side {
            Color::White => (WK, WQ, 4),
            Color::Black => (BK, BQ, 60),
        };
        let enemy = self.side.other();
        if from != home || self.castling & (short | long) == 0 || self.is_attacked(home, enemy) { return; }
        let empty = |s: u8| self.board[s as usize].is_none();
        let safe = |s: u8| !self.is_attacked(s, enemy);
        if self.castling & short != 0 && empty(home + 1) && empty(home + 2) && safe(home + 1) && safe(home + 2) {
            out.push(Move { from, to: home + 2, promotion: None });
        }
        if self.castling & long != 0 && empty(home - 1) && empty(home - 2) && empty(home - 3)
            && safe(home - 1) && safe(home - 2)
        {
            out.push(Move { from, to: home - 2, promotion: None });
        }
    }

    pub fn legal_moves(&self) -> Vec<Move> {
        let mut moves = Vec::with_capacity(48);
        self.pseudo_moves(&mut moves);
        moves.retain(|&m| {
            let next = self.make_move(m);
            !next.is_attacked(next.king_square(self.side), next.side)
        });
        moves
    }

    pub fn is_capture(&self, m: Move) -> bool {
        self.board[m.to as usize].is_some()
            || (self.ep == Some(m.to) && self.board[m.from as usize].is_some_and(|p| p.kind == Kind::Pawn))
    }

    /// La casella en passant si registra solo se la cattura è davvero legale
    /// (conta per la triplice ripetizione).
    pub(crate) fn set_en_passant(&mut self, target: u8) {
        let us = self.side;
        let rank = if us == Color::White { 5 } else { 2 };
        if target / 8 != rank || self.board[target as usize].is_some() { return; }
        let pawn = |s: u8, color| self.board[s as usize] == Some(Piece { color, kind: Kind::Pawn });
        let Some(victim) = offset(target, 0, -forward(us)) else { return };
        if !pawn(victim, us.other()) { return; }
        let ok = [-1, 1].iter().filter_map(|&f| offset(victim, f, 0)).any(|from| {
            if !pawn(from, us) { return false; }
            let mut p = *self;
            p.ep = Some(target);
            let next = p.make_move(Move { from, to: target, promotion: None });
            !next.is_attacked(next.king_square(us), us.other())
        });
        if ok { self.ep = Some(target); }
    }

    /// Esegue una mossa pseudo-legale restituendo la nuova posizione.
    pub fn make_move(&self, m: Move) -> Position {
        let mut p = *self;
        let (from, to) = (m.from as usize, m.to as usize);
        let piece = p.board[from].expect("casella di partenza occupata");
        let capture = self.is_capture(m);
        if piece.kind == Kind::Pawn && self.ep == Some(m.to) {
            p.board[(m.to as i8 - 8 * forward(self.side)) as usize] = None;
        }
        p.board[from] = None;
        p.board[to] = Some(match m.promotion {
            Some(kind) => Piece { kind, ..piece },
            None => piece,
        });
        if piece.kind == Kind::King && m.from.abs_diff(m.to) == 2 {
            let (rf, rt) = if m.to > m.from { (from + 3, from + 1) } else { (from - 4, from - 1) };
            p.board[rt] = p.board[rf].take();
        }
        for (sq, lost) in [(4, WK | WQ), (7, WK), (0, WQ), (60, BK | BQ), (63, BK), (56, BQ)] {
            if from == sq || to == sq { p.castling &= !lost; }
        }
        p.halfmove = if piece.kind == Kind::Pawn || capture { 0 } else { p.halfmove.saturating_add(1) };
        if self.side == Color::Black { p.fullmove = p.fullmove.saturating_add(1); }
        p.side = self.side.other();
        p.ep = None;
        if piece.kind == Kind::Pawn && m.from.abs_diff(m.to) == 16 {
            p.set_en_passant((m.from + m.to) / 2);
        }
        p
    }

    /// Mossa "nulla" usata dall'IA: passa il turno.
    pub fn pass(&self) -> Position {
        Position { side: self.side.other(), ep: None, halfmove: 0, ..*self }
    }

    pub fn insufficient_material(&self) -> bool {
        let mut knights = 0;
        let mut bishops = [0; 2];
        for (sq, p) in self.board.iter().enumerate() {
            match p.map(|p| p.kind) {
                Some(Kind::Pawn | Kind::Rook | Kind::Queen) => return false,
                Some(Kind::Knight) => knights += 1,
                Some(Kind::Bishop) => bishops[(sq / 8 + sq % 8) % 2] += 1,
                _ => {}
            }
        }
        let b = bishops[0] + bishops[1];
        (knights == 0 && (bishops[0] == 0 || bishops[1] == 0)) || (knights == 1 && b == 0)
    }

    /// Notazione algebrica standard (SAN) di una mossa legale.
    pub fn san(&self, m: Move) -> String {
        let piece = self.board[m.from as usize].expect("mossa valida");
        let mut s = String::new();
        if piece.kind == Kind::King && m.from.abs_diff(m.to) == 2 {
            s += if m.to > m.from { "O-O" } else { "O-O-O" };
        } else {
            let from = square_name(m.from);
            if piece.kind != Kind::Pawn {
                s.push(piece.kind.letter());
                let rivals: Vec<Move> = self.legal_moves().into_iter()
                    .filter(|o| o.to == m.to && o.from != m.from && self.board[o.from as usize] == Some(piece))
                    .collect();
                if !rivals.is_empty() {
                    if rivals.iter().all(|o| o.from % 8 != m.from % 8) { s += &from[..1]; }
                    else if rivals.iter().all(|o| o.from / 8 != m.from / 8) { s += &from[1..]; }
                    else { s += &from; }
                }
            }
            if self.is_capture(m) {
                if piece.kind == Kind::Pawn { s += &from[..1]; }
                s.push('x');
            }
            s += &square_name(m.to);
            if let Some(k) = m.promotion { s.push('='); s.push(k.letter()); }
        }
        let next = self.make_move(m);
        if next.in_check() {
            s.push(if next.legal_moves().is_empty() { '#' } else { '+' });
        }
        s
    }

    /// Interpreta una mossa in SAN o in notazione coordinata.
    pub fn parse_move(&self, text: &str) -> Option<Move> {
        let clean = |s: &str| s.trim_end_matches(['+', '#', '!', '?']).replace('0', "O").replace('=', "");
        let wanted = clean(text);
        self.legal_moves().into_iter().find(|&m| m.uci() == text || clean(&self.san(m)) == wanted)
    }

    /// Conta i nodi dell'albero delle mosse (verifica del generatore).
    pub fn perft(&self, depth: u32) -> u64 {
        if depth == 0 { return 1; }
        self.legal_moves().iter().map(|&m| self.make_move(m).perft(depth - 1)).sum()
    }
}

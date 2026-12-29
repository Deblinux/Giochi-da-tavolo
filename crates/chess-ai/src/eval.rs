use chess_core::{Color, Kind, Position};

pub(crate) const VALUE: [i32; 6] = [100, 320, 330, 500, 900, 0];

/// Bonus posizionale calcolato (dal punto di vista di chi muove "verso l'alto").
fn square_bonus(kind: Kind, f: i32, r: i32, endgame: bool) -> i32 {
    // 0 sul bordo, 6 al centro
    let center = f.min(7 - f) + r.min(7 - r);
    match kind {
        Kind::Pawn => {
            let central = if (3..=4).contains(&f) && r >= 2 { 15 } else { 0 };
            (r - 1) * if endgame { 14 } else { 6 } + central
        }
        Kind::Knight => center * 10 - 30,
        Kind::Bishop => center * 5 - 12 - if r == 0 { 12 } else { 0 },
        Kind::Rook => if r == 6 { 25 } else if (3..=4).contains(&f) { 8 } else { 0 },
        Kind::Queen => center * 3 - 8,
        Kind::King => {
            if endgame { center * 12 - 36 }
            else if r == 0 { if f <= 2 || f >= 6 { 35 } else { 0 } }
            else { -20 * r.min(4) }
        }
    }
}

/// Valutazione in centipedoni, positiva se è meglio per chi ha il tratto.
pub(crate) fn evaluate(p: &Position) -> i32 {
    let mut pawns = [[0u8; 8]; 2];
    // traversa del pedone più arretrato (vista dal proprietario), per colonna
    let mut rearmost = [[8i32; 8]; 2];
    let mut pieces = Vec::with_capacity(32);
    let mut heavy = 0;
    for sq in 0..64u8 {
        let Some(pc) = p.piece_at(sq) else { continue };
        let c = pc.color as usize;
        let f = (sq % 8) as usize;
        let r = if pc.color == Color::White { (sq / 8) as i32 } else { 7 - (sq / 8) as i32 };
        if pc.kind == Kind::Pawn {
            pawns[c][f] += 1;
            rearmost[c][f] = rearmost[c][f].min(r);
        } else if pc.kind != Kind::King {
            heavy += VALUE[pc.kind as usize];
        }
        pieces.push((c, pc.kind, f, r));
    }
    let endgame = heavy <= 2600;
    let mut score = [0i32; 2];
    let mut bishops = [0; 2];
    for &(c, kind, f, r) in &pieces {
        let e = 1 - c;
        let mut s = VALUE[kind as usize] + square_bonus(kind, f as i32, r, endgame);
        let files = f.saturating_sub(1)..=(f + 1).min(7);
        match kind {
            Kind::Pawn => {
                if pawns[c][f] > 1 { s -= 12; }
                if files.clone().all(|x| x == f || pawns[c][x] == 0) { s -= 14; }
                // passato: nessun pedone avversario davanti sulle colonne vicine
                if files.clone().all(|x| pawns[e][x] == 0 || 7 - rearmost[e][x] <= r) {
                    s += [0, 10, 15, 25, 45, 75, 120, 0][r as usize];
                }
            }
            Kind::Bishop => bishops[c] += 1,
            Kind::Rook => {
                if pawns[c][f] == 0 { s += if pawns[e][f] == 0 { 25 } else { 12 }; }
            }
            Kind::King if !endgame => {
                s -= files.filter(|&x| pawns[c][x] == 0).count() as i32 * 15;
            }
            _ => {}
        }
        score[c] += s;
    }
    for c in 0..2 {
        if bishops[c] >= 2 { score[c] += 30; }
    }
    let white = score[0] - score[1];
    10 + if p.side_to_move() == Color::White { white } else { -white }
}

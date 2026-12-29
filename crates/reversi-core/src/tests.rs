use crate::Color::{Black, White};
use crate::*;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

const EMPTY: &str = "........";

fn names(p: &Position) -> Vec<String> {
    p.legal_moves().into_iter().map(square_name).collect()
}

fn perft(p: &Position, depth: u32) -> u64 {
    if depth == 0 { return 1; }
    let moves = p.legal_moves();
    if moves.is_empty() {
        return if p.is_over() { 1 } else { perft(&p.pass(), depth - 1) };
    }
    moves.iter().map(|&m| perft(&p.play(m).unwrap(), depth - 1)).sum()
}

fn limits(max_depth: u32) -> Limits {
    Limits { max_depth, time: Duration::from_secs(2), max_nodes: 0, noise: 0, endgame_empties: 8 }
}

#[test]
fn apertura() {
    let p = Position::default();
    assert_eq!(p.side_to_move(), Black);
    assert_eq!(names(&p), ["d3", "c4", "f5", "e6"]);
    assert_eq!((p.count(Black), p.count(White)), (2, 2));
}

#[test]
fn perft_di_riferimento() {
    for (depth, nodes) in [4, 12, 56, 244, 1396, 8200, 55092].into_iter().enumerate() {
        assert_eq!(perft(&Position::default(), depth as u32 + 1), nodes);
    }
}

#[test]
fn ribalta_in_otto_direzioni() {
    let p = Position::from_rows(
        ["........", ".B.B.B..", "..WWW...", ".BW.WB..", "..WWW...", ".B.B.B..", EMPTY, EMPTY], Black);
    let next = p.play(27).unwrap();
    assert_eq!(next.count(White), 0);
    assert_eq!(next.count(Black), 17);
}

#[test]
fn il_bordo_non_si_avvolge() {
    // h1 bianca e a2 nera sono consecutive nell'indice, ma non sulla stessa riga
    let p = Position::from_rows([".....BWW", "B.......", EMPTY, EMPTY, EMPTY, EMPTY, EMPTY, EMPTY], Black);
    assert!(p.legal_moves().is_empty());
}

#[test]
fn passaggio_automatico_e_annulla() {
    // dopo c1 il Bianco non ha mosse, il Nero può ancora giocare in c3
    let p = Position::from_rows(["BW......", EMPTY, "BW......", EMPTY, EMPTY, EMPTY, EMPTY, EMPTY], Black);
    let mut g = Game::from_position(p);
    assert!(g.play(2));
    assert_eq!(g.history(), ["c1", "passa"]);
    assert_eq!(g.position().side_to_move(), Black);
    assert!(g.last_was_pass());
    g.goto(1); // indietro: salta la posizione del passaggio
    assert_eq!(g.cursor(), 0);
    g.goto(1); // avanti
    assert_eq!(g.cursor(), 2);
    assert!(g.play(18));
    assert!(matches!(g.outcome(), Some(Outcome::Win { winner: Black, white: 0, .. })));
}

#[test]
fn fine_a_tavoliere_pieno_e_pareggio() {
    let full = Position::from_rows(
        ["BBBBBBBB", "BBBBBBBB", "BBBBBBBB", "BBBBBBBB", "WWWWWWWW", "WWWWWWWW", "WWWWWWWW", "WWWWWWWW"], Black);
    assert!(full.is_over());
    assert_eq!(Game::from_position(full).outcome(), Some(Outcome::Draw(32)));
}

#[test]
fn cronologia_tronca_il_seguito() {
    let mut g = Game::new();
    assert!(g.play(19));
    assert!(g.play(g.position().legal_moves()[0]));
    g.goto(0);
    assert!(g.play(26));
    assert_eq!(g.history(), ["c4"]);
    assert!(!g.play(0));
}

#[test]
fn ia_prende_l_angolo() {
    let p = Position::from_rows([".WB.....", EMPTY, EMPTY, "...BW...", "...WB...", EMPTY, EMPTY, EMPTY], Black);
    assert_eq!(search(&p, limits(4), &AtomicBool::new(false)), Some(0));
}

#[test]
fn ia_completa_una_partita_entro_i_limiti() {
    let mut g = Game::new();
    let l = Limits { max_nodes: 3_000, noise: 20, ..limits(5) };
    while g.outcome().is_none() {
        let m = search(g.position(), l, &AtomicBool::new(false)).unwrap();
        assert!(g.play(m));
    }
    let p = g.position();
    assert!(p.count(Black) + p.count(White) <= 64);
}

#[test]
fn cancellazione_attende_il_thread() {
    let l = Limits { time: Duration::from_secs(60), ..limits(60) };
    let t = Thinker::start(&Game::new(), l, || {});
    std::thread::sleep(Duration::from_millis(50));
    let start = Instant::now();
    drop(t);
    assert!(start.elapsed() < Duration::from_secs(1));
}

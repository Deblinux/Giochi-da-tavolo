use crate::Color::{Black as B, White as W};
use crate::*;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

fn moves(p: &Position) -> Vec<String> {
    let mut v: Vec<String> = p.legal_moves().iter().map(Move::notation).collect();
    v.sort();
    v
}

fn limits(max_depth: u32) -> Limits {
    Limits { max_depth, time: Duration::from_secs(2), max_nodes: 0, noise: 0 }
}

#[test]
fn posizione_iniziale() {
    let p = Position::default();
    assert_eq!(moves(&p).len(), 7);
    assert_eq!((0..64).filter(|&s| p.piece_at(s).is_some()).count(), 24);
    assert!(p.piece_at(0).is_none() && p.piece_at(7).is_some()); // a1 chiara, h1 scura
}

#[test]
fn presa_obbligatoria_e_solo_in_avanti() {
    let p = Position::from_pieces(&[("c3", W, false), ("d4", B, false), ("g1", W, false)], W);
    assert_eq!(moves(&p), ["c3xe5"]);
    let back = Position::from_pieces(&[("e5", W, false), ("d4", B, false)], W);
    assert!(back.legal_moves().iter().all(|m| m.captures.is_empty()));
}

#[test]
fn la_pedina_non_prende_la_dama() {
    let p = Position::from_pieces(&[("c3", W, false), ("d4", B, true)], W);
    assert!(p.legal_moves().iter().all(|m| m.captures.is_empty()));
}

#[test]
fn obbligo_del_maggior_numero() {
    let p = Position::from_pieces(&[("a2", W, false), ("b3", B, false), ("e2", W, false), ("f3", B, false), ("f5", B, false)], W);
    assert_eq!(moves(&p), ["e2xg4xe6"]);
}

#[test]
fn a_parita_si_prende_con_la_dama_e_le_dame() {
    let p = Position::from_pieces(&[("a2", W, false), ("b3", B, false), ("e2", W, true), ("f3", B, false)], W);
    assert_eq!(moves(&p), ["e2xg4"]);
    let q = Position::from_pieces(&[("c3", W, true), ("b4", B, false), ("d4", B, true)], W);
    assert_eq!(moves(&q), ["c3xe5"]);
}

#[test]
fn la_promozione_ferma_la_presa() {
    let p = Position::from_pieces(&[("b6", W, false), ("c7", B, false), ("e7", B, false)], W);
    assert_eq!(moves(&p), ["b6xd8"]);
    let next = p.make_move(&p.legal_moves()[0]);
    assert!(next.piece_at(59).unwrap().king);
}

#[test]
fn vittoria_annulla_e_ripetizione() {
    let p = Position::from_pieces(&[("c3", W, false), ("d4", B, false)], W);
    let mut g = Game::from_position(p);
    assert!(g.play(&p.legal_moves()[0]));
    assert_eq!(g.outcome(), Some(Outcome::Win(W)));
    g.goto(0);
    assert_eq!(g.outcome(), None);

    let mut g = Game::from_position(Position::from_pieces(&[("b1", W, true), ("g8", B, true)], W));
    for _ in 0..2 {
        for n in ["b1-c2", "g8-f7", "c2-b1", "f7-g8"] {
            let m = g.position().legal_moves().into_iter().find(|m| m.notation() == n).unwrap();
            assert!(g.play(&m));
        }
    }
    assert_eq!(g.outcome(), Some(Outcome::Repetition));
}

#[test]
fn ia_evita_di_regalare_e_rispetta_i_limiti() {
    let p = Position::default();
    let m = search(&p, &[], limits(5), &AtomicBool::new(false)).unwrap();
    assert!(p.legal_moves().contains(&m));
    let start = Instant::now();
    search(&p, &[], Limits { max_nodes: 5_000, ..limits(40) }, &AtomicBool::new(false));
    assert!(start.elapsed() < Duration::from_secs(1));
    // c3-d4 sarebbe presa da e5: l'alternativa c3-b4 è sicura
    let q = Position::from_pieces(&[("c3", W, false), ("e5", B, false), ("h8", B, false)], W);
    assert_eq!(search(&q, &[], limits(4), &AtomicBool::new(false)).unwrap().notation(), "c3-b4");
}

#[test]
fn ia_completa_una_partita() {
    let mut g = Game::new();
    while g.outcome().is_none() && g.len() < 400 {
        let m = search(g.position(), &[], Limits { noise: 40, ..limits(3) }, &AtomicBool::new(false)).unwrap();
        assert!(g.play(&m));
    }
    assert!(g.len() > 20);
}

#[test]
fn cancellazione_attende_il_thread() {
    let t = Thinker::start(&Game::new(), Limits { time: Duration::from_secs(60), ..limits(60) }, || {});
    std::thread::sleep(Duration::from_millis(50));
    let start = Instant::now();
    drop(t);
    assert!(start.elapsed() < Duration::from_secs(1));
}

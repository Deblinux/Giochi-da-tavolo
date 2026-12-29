use crate::Color::{Black as B, White as W};
use crate::*;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

fn notations(p: &Position) -> Vec<String> { p.legal_moves().iter().map(Move::notation).collect() }

fn limits(max_depth: u32) -> Limits {
    Limits { max_depth, time: Duration::from_secs(2), max_nodes: 0, noise: 0 }
}

fn play(g: &mut Game, n: &str) {
    let m = g.position().legal_moves().into_iter().find(|m| m.notation() == n).unwrap_or_else(|| panic!("{n}"));
    assert!(g.play(m));
}

#[test]
fn tavoliere_coerente() {
    let edges: usize = (0..24).map(|p| crate::rules::neighbors(p).count_ones() as usize).sum();
    assert_eq!(edges, 64);
    assert_eq!(Position::default().legal_moves().len(), 24);
}

#[test]
fn piazzamento_e_tris_con_rimozione() {
    let mut g = Game::new();
    for n in ["a1", "a7", "d1", "d7"] { play(&mut g, n); }
    let moves = notations(g.position());
    assert!(moves.contains(&"g1xa7".to_string()) && !moves.contains(&"g1".to_string()));
    play(&mut g, "g1xa7");
    assert_eq!((g.position().on_board(B), g.position().in_hand(B)), (1, 7));
    g.goto(4);
    assert_eq!(g.position().on_board(B), 2);
}

#[test]
fn non_si_rompe_un_mulino_se_ci_sono_alternative() {
    let p = Position::from_points(&["a1", "d1", "g4", "c3"], &["a7", "d7", "g7", "b2"], W);
    let removed: Vec<String> = notations(&p).into_iter().filter(|n| n.starts_with("g4-g1x")).collect();
    assert_eq!(removed, ["g4-g1xb2"]);
}

#[test]
fn movimento_adiacente_e_volo() {
    let four = Position::from_points(&["a1", "b2", "c3", "d5"], &["g7", "g4", "f6"], W);
    assert!(!notations(&four).contains(&"a1-g1".to_string()));
    assert!(notations(&four).contains(&"a1-d1".to_string()));
    let three = Position::from_points(&["a1", "b2", "c3"], &["g7", "g4", "f6", "e5"], W);
    assert!(three.flying(W) && notations(&three).contains(&"a1-g1".to_string()));
}

#[test]
fn si_perde_con_due_pedine_o_bloccati() {
    let two = Position::from_points(&["a1", "d1", "g4"], &["a7", "d7", "b2"], W);
    let mut g = Game::from_position(two);
    play(&mut g, "g4-g1xa7");
    assert_eq!(g.outcome(), Some(Outcome::Win(W)));
    // il Nero ha quattro pedine ma nessun punto adiacente libero
    let p = Position::from_points(&["d1", "f4", "d7", "g1", "a4"], &["a1", "a7", "g7", "g4"], B);
    assert_eq!(Game::from_position(p).outcome(), Some(Outcome::Win(W)));
}

#[test]
fn ripetizione() {
    let p = Position::from_points(&["a1", "b2", "c3", "d5"], &["g7", "f6", "e5", "d3"], W);
    let mut g = Game::from_position(p);
    for _ in 0..2 {
        for n in ["a1-d1", "g7-d7", "d1-a1", "d7-g7"] { play(&mut g, n); }
    }
    assert_eq!(g.outcome(), Some(Outcome::Repetition));
}

#[test]
fn ia_chiude_il_tris_e_si_ferma() {
    let mut g = Game::new();
    for n in ["a1", "a7", "d1", "d7"] { play(&mut g, n); }
    let m = search(g.position(), &[], limits(4), &AtomicBool::new(false)).unwrap();
    assert!(m.to == 2 && m.remove.is_some(), "{}", m.notation());
    let start = Instant::now();
    let t = Thinker::start(&Game::new(), Limits { time: Duration::from_secs(60), ..limits(30) }, || {});
    std::thread::sleep(Duration::from_millis(50));
    drop(t);
    assert!(start.elapsed() < Duration::from_secs(1));
}

#[test]
fn ia_completa_una_partita() {
    let mut g = Game::new();
    let l = Limits { max_nodes: 2_000, noise: 30, ..limits(3) };
    while g.outcome().is_none() && g.history().len() < 600 {
        let m = search(g.position(), &[], l, &AtomicBool::new(false)).unwrap();
        assert!(g.play(m));
    }
    assert!(g.outcome().is_some());
}

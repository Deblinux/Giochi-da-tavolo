use crate::*;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

fn mv(fr: usize, fc: usize, tr: usize, tc: usize) -> Move {
    Move { from: fr * N + fc, to: tr * N + tc }
}

fn limits(max_depth: u32) -> Limits {
    Limits { max_depth, time: Duration::from_secs(2), max_nodes: 0, noise: 0 }
}

#[test]
fn posizione_iniziale() {
    let g = Game::new();
    let p = g.position();
    assert_eq!(p.turn(), Color::White);
    assert_eq!(p.scores(), (0, 0));
    assert_eq!(p.code_at(0), 1);
    assert_eq!(p.code_at(63), 2);
    assert!(p.legal_moves().contains(&mv(3, 3, 4, 3)));
    assert!(p.outcome().is_none());
}

#[test]
fn salti_a_catena() {
    let mut p = Position::default();
    p.cells = [0; SQUARES];
    p.cells[0] = 1;
    for sq in [1, 3, 5] { p.cells[sq] = 2; }
    let d = p.destinations(0);
    assert!(d.contains(&2) && d.contains(&4) && d.contains(&6));
    let next = p.play(mv(0, 0, 0, 6)).unwrap();
    assert_eq!(next.code_at(6), 1);
    assert_eq!(next.code_at(0), 0);
    assert_eq!(next.turn(), Color::Black);
}

#[test]
fn vittoria_occupando_il_triangolo() {
    let mut p = Position::default();
    p.cells = [0; SQUARES];
    for &sq in &TOP[1..] { p.cells[sq] = 2; }
    p.cells[28] = 2;
    for &sq in &BOTTOM[1..] { p.cells[sq] = 1; }
    p.cells[62] = 1;
    assert_eq!(p.play(mv(7, 6, 7, 7)).unwrap().outcome(), Some(Outcome::Win(Color::White)));
}

#[test]
fn undo_redo_e_mosse_illegali() {
    let mut g = Game::new();
    assert!(g.play(mv(3, 3, 4, 3)));
    assert!(g.play(mv(4, 4, 3, 4)));
    assert_eq!(g.history(), ["d4d5", "e5e4"]);
    assert!(!g.play(mv(0, 0, 7, 7)));
    g.goto(1);
    assert_eq!(g.position().code_at(4 * N + 3), 1);
    assert!(g.play(mv(4, 4, 3, 4)));
    assert_eq!(g.cursor(), 2);
    assert_eq!(g.position().code_at(3 * N + 4), 2);
    assert_eq!(g.position().code_at(4 * N + 4), 0);
}

#[test]
fn ia_chiude_e_cancellabile() {
    let mut p = Position::default();
    p.cells = [0; SQUARES];
    for &sq in &TOP[1..] { p.cells[sq] = 2; }
    p.cells[28] = 2;
    for &sq in &BOTTOM[1..] { p.cells[sq] = 1; }
    p.cells[62] = 1;
    let m = search(&p, limits(1), &AtomicBool::new(false)).unwrap();
    assert_eq!(p.play(m).unwrap().outcome(), Some(Outcome::Win(Color::White)));
    let start = Instant::now();
    let l = Limits { max_nodes: 5_000, ..limits(42) };
    assert!(search(&Position::default(), l, &AtomicBool::new(false)).is_some());
    let t = Thinker::start(&Position::default(), Limits { time: Duration::from_secs(60), ..limits(42) }, || {});
    std::thread::sleep(Duration::from_millis(50));
    drop(t);
    assert!(start.elapsed() < Duration::from_secs(2));
}

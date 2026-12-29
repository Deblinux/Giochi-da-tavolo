use crate::*;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

fn limits(max_depth: u32) -> Limits {
    Limits { max_depth, time: Duration::from_secs(2), max_nodes: 0, noise: 0 }
}

#[test]
fn rotazione_quadranti() {
    assert_eq!(quadrant_of(0), 0);
    assert_eq!(quadrant_of(2), 0);
    assert_eq!(quadrant_of(3), 1);
    assert_eq!(quadrant_of(6 * 3 + 2), 2);
    assert_eq!(quadrant_of(5 * 6 + 5), 3);
    assert_eq!(rotate_cell(0, 1), 2);
    assert_eq!(rotate_cell(2, 1), 14);
    assert_eq!(rotate_cell(0, -1), 12);
    assert_eq!(rotate_cell(8, -1), 1);
    let mut g = Game::new();
    assert!(g.play(Move { sq: 0, quad: 0, dir: 1 }));
    assert_eq!(g.position().piece_at(2), Some(Color::White));
    assert_eq!(g.position().piece_at(0), None);
}

#[test]
fn cinque_in_fila_e_fine_partita() {
    let mut p = Position::default();
    for sq in [0, 1, 2, 4, 5] { p.cells[sq] = 1; }
    for sq in [6, 7, 8] { p.cells[sq] = 2; }
    p.placed = 8;
    p.turn = Color::White;
    let m = Move { sq: 3, quad: 2, dir: 1 };
    let next = p.play(m).unwrap();
    assert_eq!(next.outcome(), Some(Outcome::Win(Color::White)));
    assert_eq!(next.winning_line(), Some([0, 1, 2, 3, 4]));
    assert_eq!(p.placed + 1, next.placed());
}

#[test]
fn undo_redo_e_mosse_illegali() {
    let mut g = Game::new();
    assert!(g.play(Move { sq: 0, quad: 0, dir: 1 }));
    assert!(g.play(Move { sq: 10, quad: 3, dir: -1 }));
    assert_eq!(g.history(), ["a1Q1+", "e2Q4-"]);
    assert!(!g.play(Move { sq: 2, quad: 0, dir: 1 }));
    assert!(!g.play(Move { sq: 4, quad: 4, dir: 1 }));
    g.goto(1);
    assert!(g.play(Move { sq: 35, quad: 0, dir: -1 }));
    assert_eq!(g.cursor(), 2);
    assert_eq!(g.history().len(), 2);
    assert_eq!(g.position().piece_at(35), Some(Color::Black));
}

#[test]
fn ia_trova_la_vittoria_e_cancellabile() {
    let mut p = Position::default();
    for sq in [0, 1, 2, 4, 5] { p.cells[sq] = 1; }
    for sq in [6, 7, 8] { p.cells[sq] = 2; }
    p.placed = 8;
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

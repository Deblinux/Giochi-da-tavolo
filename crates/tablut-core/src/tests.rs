use crate::*;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

fn mv(fr: usize, fc: usize, tr: usize, tc: usize) -> Move {
    Move { from: fr * N + fc, to: tr * N + tc }
}

fn game(moves: &[Move]) -> Game {
    let mut g = Game::new();
    for &m in moves { assert!(g.play(m), "mossa {m:?}"); }
    g
}

fn limits(max_depth: u32) -> Limits {
    Limits { max_depth, time: Duration::from_secs(2), max_nodes: 0, noise: 0 }
}

#[test]
fn posizione_iniziale() {
    let g = Game::new();
    let p = g.position();
    assert_eq!(p.turn(), Color::White);
    assert_eq!(p.scores(), (8, 16));
    assert_eq!(p.king_square(), Some(4 * N + 4));
    assert_eq!(p.piece_at(4, 4), Some("Re"));
    assert_eq!(p.piece_at(0, 2), Some("Nero"));
    assert!(!p.legal_moves().is_empty());
    assert!(p.outcome().is_none());
}

#[test]
fn fuga_del_re() {
    let mut g = game(&[
        mv(4, 3, 4, 2), mv(0, 2, 0, 1),
        mv(4, 2, 3, 2), mv(8, 2, 8, 1),
        mv(4, 4, 4, 0),
    ]);
    assert_eq!(g.outcome(), Some(Outcome::Win(Color::White)));
    assert_eq!(g.position().king_square(), Some(4 * N));
    assert!(!g.play(mv(0, 4, 0, 5)));
}

#[test]
fn cattura_per_custodia() {
    let mut p = Position::default();
    p.cells = [0; N * N];
    p.cells[2 * N + 2] = 3;
    p.cells[4 * N + 3] = 1;
    p.cells[4 * N + 2] = 2;
    p.cells[4 * N + 5] = 2;
    p.white = 1;
    p.black = 2;
    p.turn = Color::Black;
    let next = p.play(mv(4, 5, 4, 4)).unwrap();
    assert_eq!(next.scores(), (0, 2));
    assert_eq!(next.piece_at(4, 3), None);
    assert_eq!(next.turn(), Color::White);
}

#[test]
fn re_catturato_da_quattro_lati() {
    let mut p = Position::default();
    p.cells = [0; N * N];
    p.cells[4 * N + 4] = 3;
    for (r, c) in [(3, 4), (5, 4), (4, 3), (4, 5)] { p.cells[r * N + c] = 2; }
    p.white = 0;
    p.black = 4;
    assert_eq!(p.outcome(), Some(Outcome::Win(Color::Black)));
}

#[test]
fn undo_redo_e_mosse_illegali() {
    let mut g = game(&[mv(4, 3, 4, 2), mv(0, 2, 0, 1)]);
    assert_eq!(g.history(), ["d5c5", "c1b1"]);
    assert!(!g.play(mv(4, 4, 4, 0)));
    g.goto(1);
    assert_eq!(g.position().piece_at(4, 2), Some("Bianco"));
    assert_eq!(g.position().piece_at(4, 2), Some("Bianco"));
    assert!(g.play(mv(3, 0, 4, 0)));
    assert_eq!(g.cursor(), 2);
    assert_eq!(g.position().piece_at(4, 0), Some("Nero"));
    assert_eq!(g.position().piece_at(0, 1), None);
}

#[test]
fn ia_gioca_e_rispetta_i_limiti() {
    let g = game(&[
        mv(4, 3, 4, 2), mv(0, 2, 0, 1),
        mv(4, 2, 3, 2), mv(8, 2, 8, 1),
    ]);
    assert_eq!(search(g.position(), limits(1), &AtomicBool::new(false)), Some(mv(4, 4, 4, 0)));
    let start = Instant::now();
    let l = Limits { max_nodes: 5_000, ..limits(42) };
    assert!(search(&Position::default(), l, &AtomicBool::new(false)).is_some());
    let t = Thinker::start(&Position::default(), Limits { time: Duration::from_secs(60), ..limits(42) }, || {});
    std::thread::sleep(Duration::from_millis(50));
    drop(t);
    assert!(start.elapsed() < Duration::from_secs(2));
}

#[test]
fn entrare_tra_due_nemici_non_cattura() {
    use crate::rules::{BLACK, KING, WHITE};
    let mut p = Position::default();
    p.cells = [0; N * N];
    p.cells[4 * N + 4] = KING;
    for sq in [2 * N + 1, 2 * N + 3] { p.cells[sq] = BLACK; }
    p.cells[5 * N + 2] = WHITE;
    p.cells[7 * N + 7] = BLACK;
    (p.white, p.black) = (1, 3);
    p.turn = Color::White;
    let p = p.play(Move { from: 5 * N + 2, to: 2 * N + 2 }).unwrap();
    let p = p.play(Move { from: 7 * N + 7, to: 7 * N + 6 }).unwrap();
    assert_eq!(p.code_at(2, 2), WHITE);
}

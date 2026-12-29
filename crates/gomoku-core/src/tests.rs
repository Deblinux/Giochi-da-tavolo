use crate::*;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

fn game(moves: &[(usize, usize)]) -> Game {
    let mut g = Game::new();
    for &(r, c) in moves { assert!(g.play(r, c), "casa ({r},{c})"); }
    g
}

fn limits(max_depth: u32) -> Limits {
    Limits { max_depth, time: Duration::from_secs(2), max_nodes: 0, noise: 0 }
}

#[test]
fn vittoria_nelle_quattro_direzioni() {
    let cases: [(&[(usize, usize); 5], &[(usize, usize); 4]); 4] = [
        (&[(7, 2), (7, 3), (7, 4), (7, 5), (7, 6)], &[(0, 0), (0, 1), (0, 2), (0, 3)]),
        (&[(2, 7), (3, 7), (4, 7), (5, 7), (6, 7)], &[(0, 0), (1, 0), (2, 0), (3, 0)]),
        (&[(2, 2), (3, 3), (4, 4), (5, 5), (6, 6)], &[(0, 10), (0, 11), (0, 12), (0, 13)]),
        (&[(2, 10), (3, 9), (4, 8), (5, 7), (6, 6)], &[(0, 0), (1, 0), (2, 0), (3, 0)]),
    ];
    for (white, black) in cases {
        let mut moves = Vec::new();
        for i in 0..5 {
            moves.push(white[i]);
            if i < 4 { moves.push(black[i]); }
        }
        let mut g = game(&moves);
        assert_eq!(g.outcome(), Some(Outcome::Win(Color::White)), "{moves:?}");
        assert!(!g.play(14, 14));
    }
}

#[test]
fn quattro_non_vince_e_undo_redo() {
    let mut g = game(&[(7, 2), (0, 0), (7, 3), (0, 1), (7, 4), (0, 2), (7, 5), (0, 3)]);
    assert_eq!(g.outcome(), None);
    assert!(!g.play(7, 2));
    assert_eq!(g.history().last().unwrap(), "D1");
    assert!(g.play(7, 6));
    assert_eq!(g.outcome(), Some(Outcome::Win(Color::White)));
    g.goto(7);
    assert_eq!(g.position().disc_at(7, 6), None);
    assert!(g.play(8, 8));
    assert_eq!(g.history().last().unwrap(), "I9");
    assert_eq!(g.cursor(), 8);
    assert_eq!(g.position().disc_at(8, 8), Some(Color::Black));
}

#[test]
fn bordi_e_coordinate() {
    let g = game(&[(0, 0), (14, 14), (0, 14), (14, 0)]);
    assert_eq!(g.history(), ["A1", "O15", "O1", "A15"]);
    assert_eq!(g.position().last_move(), Some((14, 0)));
    assert!(g.position().play(15, 0).is_none());
    assert!(g.position().play(0, 15).is_none());
    assert_eq!(g.position().side_to_move(), Color::White);
}

#[test]
fn ia_vince_e_blocca() {
    // Bianco ha quattro in fila con un estremo coperto: chiude in (7,6)
    let g = game(&[(7, 2), (7, 1), (7, 3), (0, 0), (7, 4), (0, 1), (7, 5), (0, 2)]);
    assert_eq!(search(g.position(), limits(2), &AtomicBool::new(false)), Some(7 * SIZE + 6));
    // Nero ha quattro in fila con un estremo coperto: il Bianco deve bloccare in (7,6)
    let g = game(&[(7, 1), (7, 2), (0, 0), (7, 3), (0, 1), (7, 4), (0, 2), (7, 5)]);
    assert_eq!(search(g.position(), limits(2), &AtomicBool::new(false)), Some(7 * SIZE + 6));
    assert_eq!(search(&Position::default(), limits(1), &AtomicBool::new(false)), Some(7 * SIZE + 7));
}

#[test]
fn ia_rispetta_stop_e_nodi() {
    let start = Instant::now();
    let l = Limits { max_nodes: 5_000, ..limits(42) };
    assert!(search(&Position::default(), l, &AtomicBool::new(false)).is_some());
    let t = Thinker::start(&Position::default(), Limits { time: Duration::from_secs(60), ..limits(42) }, || {});
    std::thread::sleep(Duration::from_millis(50));
    drop(t);
    assert!(start.elapsed() < Duration::from_secs(2));
}

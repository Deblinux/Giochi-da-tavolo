use crate::*;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

fn game(moves: &[Move]) -> Game {
    let mut g = Game::new();
    for &m in moves { assert!(g.play(m), "mossa {m:?}"); }
    g
}

fn limits(max_depth: u32) -> Limits {
    Limits { max_depth, time: Duration::from_secs(2), max_nodes: 0, noise: 0 }
}

#[test]
fn sequenza_give_place() {
    let mut g = game(&[Move::Give(0), Move::Place(0)]);
    assert_eq!(g.position().turn(), Color::Black);
    assert_eq!(g.position().pending(), None);
    assert_eq!(g.position().piece_at(0), Some(0));
    assert_eq!(g.position().placed(), 1);
    assert_eq!(g.history(), ["g0", "a1"]);
    assert!(!g.play(Move::Give(0)));
    assert!(!g.play(Move::Place(1)));
    assert!(g.play(Move::Give(1)));
    assert_eq!(g.position().pending(), Some(1));
    assert!(g.play(Move::Place(1)));
    assert_eq!(g.position().turn(), Color::White);
    assert_eq!(g.position().piece_at(1), Some(1));
}

#[test]
fn quattro_in_linea_con_attributo_comune() {
    // 0=0000, 1=0001, 2=0010, 3=0011 → bit alto comune a 0
    let mut g = game(&[
        Move::Give(0), Move::Place(0),
        Move::Give(1), Move::Place(1),
        Move::Give(2), Move::Place(2),
        Move::Give(3), Move::Place(3),
    ]);
    assert_eq!(g.position().winning_line(), Some([0, 1, 2, 3]));
    assert_eq!(g.outcome(), Some(Outcome::Win(Color::White)));
    assert!(!g.play(Move::Give(5)));
}

#[test]
fn nessuna_vittoria_senza_attributo_comune() {
    // 0=0000, 3=0011, 5=0101, 10=1010 → differenza su tutti e 4 i bit
    let g = game(&[
        Move::Give(0), Move::Place(0),
        Move::Give(3), Move::Place(1),
        Move::Give(5), Move::Place(2),
        Move::Give(10), Move::Place(3),
    ]);
    assert_eq!(g.position().winning_line(), None);
    assert!(g.outcome().is_none());
}

#[test]
fn undo_redo() {
    let mut g = game(&[Move::Give(0), Move::Place(0), Move::Give(1)]);
    g.goto(1);
    assert_eq!(g.position().pending(), Some(0));
    assert!(g.play(Move::Place(5)));
    assert_eq!(g.position().pending(), None);
    assert_eq!(g.position().piece_at(5), Some(0));
    assert_eq!(g.history().len(), 2);
    assert_eq!(g.position().piece_at(0), None);
}

#[test]
fn ia_evita_regalare_la_vittoria_e_cancellabile() {
    // Sul tavolo 0,1,2: i pezzi 3..=11 regalano la vittoria (bit 2 o 3 comune)
    let g = game(&[
        Move::Give(0), Move::Place(0),
        Move::Give(1), Move::Place(1),
        Move::Give(2), Move::Place(2),
    ]);
    let m = search(g.position(), limits(2), &AtomicBool::new(false)).unwrap();
    assert!(matches!(m, Move::Give(p) if p >= 12), "non dare un pezzo che chiude: {m:?}");
    let start = Instant::now();
    let l = Limits { max_nodes: 5_000, ..limits(42) };
    assert!(search(&Position::default(), l, &AtomicBool::new(false)).is_some());
    let t = Thinker::start(&Position::default(), Limits { time: Duration::from_secs(60), ..limits(42) }, || {});
    std::thread::sleep(Duration::from_millis(50));
    drop(t);
    assert!(start.elapsed() < Duration::from_secs(2));
}

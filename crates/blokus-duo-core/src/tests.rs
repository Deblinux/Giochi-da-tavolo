use crate::*;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

fn limits(level: u8) -> Limits {
    Limits { level, time: Duration::from_secs(5), max_nodes: 3_000 }
}

fn mono(x: usize, y: usize) -> Move {
    Move { piece: 0, orient: 0, x, y }
}

#[test]
fn ventuno_pezzi_89_caselle_91_orientamenti() {
    let cells: usize = (0..PIECES).map(|p| orientations(p)[0].cells.len()).sum();
    let all: usize = (0..PIECES).map(|p| orientations(p).len()).sum();
    assert_eq!((cells, all), (89, 91));
}

#[test]
fn apertura_sulle_caselle_di_partenza() {
    let mut g = Game::default();
    assert!(!g.play(mono(0, 0)));
    assert!(g.play(mono(4, 4)));
    assert!(!g.play(mono(4, 4)));
    assert!(g.play(mono(9, 9)));
}

#[test]
fn contatto_solo_agli_angoli() {
    let mut g = Game::default();
    assert!(g.play(mono(4, 4)));
    assert!(g.play(mono(9, 9)));
    let domino = |x, y| Move { piece: 1, orient: 0, x, y };
    assert!(!g.position().is_legal(domino(5, 4)), "lato in comune");
    assert!(!g.position().is_legal(domino(7, 7)), "nessun angolo");
    assert!(!g.position().is_legal(mono(5, 5)), "pezzo già usato");
    assert!(g.play(domino(5, 5)));
}

#[test]
fn partita_completa_fino_al_punteggio() {
    let mut g = Game::default();
    let stop = AtomicBool::new(false);
    while !g.position().is_over() {
        let m = choose(g.position(), limits(1), &stop, g.cursor() as u64).unwrap();
        assert!(g.play(m));
    }
    let p = g.position();
    assert!(!p.can_move(Color::White) && !p.can_move(Color::Black));
    assert!(p.score(Color::White) <= 20);
    let len = g.history().len();
    g.goto(0);
    assert_eq!((g.cursor(), g.history().len()), (0, len));
}

#[test]
fn motore_legale_e_annullabile() {
    let start = Position::default();
    let m = choose(&start, limits(3), &AtomicBool::new(false), 5).unwrap();
    assert!(start.is_legal(m));
    let t = Thinker::start(&start, Limits { level: 3, time: Duration::from_secs(60), max_nodes: 0 }, || {});
    let clock = Instant::now();
    drop(t);
    assert!(clock.elapsed() < Duration::from_secs(1));
}

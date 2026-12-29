use crate::*;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

const fn at(r: usize, c: usize) -> usize { r * SIZE + c }

fn limits(playouts: u64) -> Limits {
    Limits { playouts, time: Duration::from_secs(20), max_nodes: 0, tactics: true }
}

/// Il Nero riempie la colonna 0 fino alla riga 9, il Bianco gioca lontano.
fn quasi_vinta() -> Game {
    let mut g = Game::default();
    for r in 0..SIZE - 1 {
        assert!(g.play(Move::Play(at(r, 0))));
        assert!(g.play(Move::Play(at(r, 5))));
    }
    g
}

#[test]
fn il_nero_vince_collegando_alto_e_basso() {
    let mut g = quasi_vinta();
    assert_eq!(g.position().winner(), None);
    assert!(g.play(Move::Play(at(SIZE - 1, 0))));
    assert_eq!(g.position().winner(), Some(Color::Black));
    assert!(!g.play(Move::Play(at(0, 9))));
    g.goto(0);
    assert_eq!(g.history().len(), 2 * SIZE - 1);
}

#[test]
fn scambio_solo_alla_seconda_mossa() {
    let mut g = Game::default();
    assert!(!g.play(Move::Swap));
    assert!(g.play(Move::Play(at(2, 7))));
    assert!(g.play(Move::Swap));
    assert_eq!(g.position().stone(at(2, 7)), None);
    assert_eq!(g.position().stone(at(7, 2)), Some(Color::White));
    assert_eq!(g.position().side_to_move(), Color::Black);
    assert!(!g.play(Move::Swap));
}

#[test]
fn il_motore_vince_e_blocca() {
    let stop = AtomicBool::new(false);
    let mut g = quasi_vinta();
    let win = choose(g.position(), limits(10), &stop, 3).unwrap();
    assert!(g.position().apply(win).unwrap().winner() == Some(Color::Black));
    // con il Bianco al tratto, il varco va chiuso
    g.goto(g.cursor() - 1);
    assert_eq!(g.position().side_to_move(), Color::White);
    let p = g.position();
    let block = choose(p, limits(10), &stop, 3).unwrap();
    assert_eq!(block, Move::Play(at(SIZE - 1, 0)));
}

#[test]
fn il_motore_restituisce_mosse_legali_e_si_ferma() {
    let start = Position::default();
    let mv = choose(&start, limits(500), &AtomicBool::new(false), 11).unwrap();
    assert!(start.apply(mv).is_some());
    let t = Thinker::start(&start, limits(u64::MAX), || {});
    let clock = Instant::now();
    drop(t);
    assert!(clock.elapsed() < Duration::from_secs(1));
}

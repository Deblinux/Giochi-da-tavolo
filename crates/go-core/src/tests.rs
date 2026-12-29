use crate::*;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

const fn at(r: usize, c: usize) -> usize { r * SIZE + c }

fn limits(playouts: u64) -> Limits {
    Limits { playouts, time: Duration::from_secs(20), max_nodes: 0 }
}

#[test]
fn cattura_nell_angolo() {
    let p = Position::from_stones(&[at(0, 1)], &[at(0, 0)], Color::Black);
    let next = p.apply(Move::Play(at(1, 0))).unwrap();
    assert_eq!(next.stone(at(0, 0)), None);
    assert_eq!(next.captures(Color::Black), 1);
}

#[test]
fn suicidio_vietato() {
    let p = Position::from_stones(&[at(0, 1), at(1, 0)], &[], Color::White);
    assert!(p.apply(Move::Play(at(0, 0))).is_none());
}

#[test]
fn ko_semplice() {
    let p = Position::from_stones(
        &[at(0, 1), at(1, 0), at(2, 1)],
        &[at(0, 2), at(1, 3), at(2, 2), at(1, 1)],
        Color::Black,
    );
    let next = p.apply(Move::Play(at(1, 2))).unwrap();
    assert_eq!(next.stone(at(1, 1)), None);
    assert!(next.apply(Move::Play(at(1, 1))).is_none(), "ripresa immediata");
}

#[test]
fn due_passaggi_chiudono_e_il_komi_decide() {
    let mut g = Game::default();
    assert!(g.play(Move::Pass) && g.play(Move::Pass));
    assert!(g.position().is_over());
    assert_eq!(g.position().leader(), Color::White);
    assert!(!g.play(Move::Play(0)));
    g.goto(0);
    assert_eq!((g.cursor(), g.history().len()), (0, 2));
}

#[test]
fn area_con_un_muro() {
    let wall: Vec<usize> = (0..SIZE).map(|r| at(r, 4)).collect();
    let p = Position::from_stones(&wall, &[], Color::White);
    assert_eq!(p.area(), [N as u16, 0]);
}

#[test]
fn occhio_riconosciuto_e_mossa_legale() {
    let p = Position::from_stones(&[at(0, 1), at(1, 0)], &[], Color::Black);
    assert!(p.is_eye(at(0, 0), Color::Black));
    let mv = choose(&Game::default(), limits(200), &AtomicBool::new(false), 7).unwrap();
    assert!(Game::default().try_move(mv).is_some());
}

#[test]
fn annullamento_rapido() {
    let t = Thinker::start(&Game::default(), limits(u64::MAX), || {});
    let start = Instant::now();
    drop(t);
    assert!(start.elapsed() < Duration::from_secs(1));
}

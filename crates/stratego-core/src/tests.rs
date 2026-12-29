use crate::rules::{Position, Rank};
use crate::*;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

fn deployed() -> Game {
    let mut g = Game::default();
    assert!(g.play(Move::Deploy(preset(0))));
    assert!(g.play(Move::Deploy(preset(1))));
    g
}

/// Scacchiera con i soli pezzi indicati più una pedina mobile per lato.
fn board(pieces: &[(usize, Color, Rank)]) -> Position {
    let mut p = Position::default();
    p.deployed = 2;
    for &(sq, color, rank) in pieces.iter().chain(&[(99, Color::White, Rank::Captain), (0, Color::Black, Rank::Captain)]) {
        p.board[sq] = Some(Piece { color, rank, revealed: false, moved: false });
    }
    p
}

fn attack(a: Rank, d: Rank) -> Position {
    let p = board(&[(80, Color::White, a), (70, Color::Black, d)]);
    p.apply(Move::Step(Step { from: 80, to: 70 })).unwrap()
}

#[test]
fn i_preset_sono_completi() {
    for i in 0..PRESETS.len() {
        for r in Rank::ALL {
            assert_eq!(preset(i).iter().filter(|&&x| x == r).count(), r.count(), "preset {i}, {r:?}");
        }
    }
}

#[test]
fn risoluzione_degli_attacchi() {
    let rank = |p: Position| p.piece(70).map(|q| (q.color, q.rank));
    assert_eq!(rank(attack(Rank::Major, Rank::Captain)), Some((Color::White, Rank::Major)));
    assert_eq!(rank(attack(Rank::Captain, Rank::Major)), Some((Color::Black, Rank::Major)));
    assert_eq!(rank(attack(Rank::Major, Rank::Major)), None);
    assert_eq!(rank(attack(Rank::Spy, Rank::Marshal)), Some((Color::White, Rank::Spy)));
    assert_eq!(rank(attack(Rank::Miner, Rank::Bomb)), Some((Color::White, Rank::Miner)));
    assert_eq!(rank(attack(Rank::Marshal, Rank::Bomb)), Some((Color::Black, Rank::Bomb)));
    assert_eq!(attack(Rank::Scout, Rank::Flag).winner(), Some(Some(Color::White)));
}

#[test]
fn laghi_esploratore_e_pezzi_fermi() {
    let p = board(&[(82, Color::White, Rank::Scout), (85, Color::White, Rank::Bomb)]);
    assert!(p.targets(82).contains(&62) && !p.targets(82).contains(&52), "il lago ferma");
    assert!(p.targets(85).is_empty());
}

#[test]
fn spola_limitata_a_tre() {
    let mut p = board(&[(80, Color::White, Rank::Miner), (9, Color::Black, Rank::Miner)]);
    let go = |p: &Position, from, to| p.apply(Move::Step(Step { from, to }));
    for (from, to, back) in [(80, 81, 19), (81, 80, 9), (80, 81, 19)] {
        p = go(&p, from, to).unwrap();
        p = go(&p, if back == 19 { 9 } else { 19 }, back).unwrap();
    }
    assert!(!p.targets(81).contains(&80));
}

#[test]
fn schieramento_nebbia_e_storico() {
    let mut g = deployed();
    assert!(!g.position().deploying());
    assert_eq!(g.position().side_to_move(), Color::White);
    let s = g.position().steps()[0];
    assert!(g.play(Move::Step(s)));
    assert_eq!(g.history()[0], "schieramento");
    g.goto(0);
    assert_eq!((g.cursor(), g.history().len()), (0, 3));
}

#[test]
fn motore_legale_e_annullabile() {
    let g = deployed();
    let limits = Limits { depth: 2, samples: 2, time: Duration::from_secs(5), max_nodes: 5_000 };
    let m = choose(g.position(), limits, &AtomicBool::new(false), 9).unwrap();
    assert!(g.position().apply(m).is_some());
    let long = Limits { depth: 6, samples: 50, time: Duration::from_secs(60), max_nodes: 0 };
    let t = Thinker::start(g.position(), long, || {});
    let clock = Instant::now();
    drop(t);
    assert!(clock.elapsed() < Duration::from_secs(1));
}

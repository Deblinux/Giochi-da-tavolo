use crate::*;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

fn game(cols: &[usize]) -> Game {
    let mut g = Game::new();
    for &c in cols { assert!(g.play(c), "colonna {c}"); }
    g
}

fn limits(max_depth: u32) -> Limits {
    Limits { max_depth, time: Duration::from_secs(2), max_nodes: 0, noise: 0 }
}

fn best(g: &Game) -> Option<usize> { search(g.position(), limits(6), &AtomicBool::new(false)) }

#[test]
fn vittoria_nelle_quattro_direzioni() {
    let cases: [&[usize]; 4] = [
        &[0, 0, 1, 1, 2, 2, 3],
        &[0, 1, 0, 1, 0, 1, 0],
        &[0, 1, 1, 2, 2, 3, 2, 3, 3, 6, 3],
        &[6, 5, 5, 4, 4, 3, 4, 3, 3, 0, 3],
    ];
    for moves in cases {
        let mut g = game(moves);
        assert_eq!(g.outcome(), Some(Outcome::Win(Color::White)), "{moves:?}");
        assert!(!g.play(4));
    }
}

#[test]
fn colonna_piena_e_bordi() {
    let mut g = game(&[0, 0, 0, 0, 0, 0]);
    assert!(!g.play(0) && !g.play(7));
    // in cima alla colonna 1 e in fondo alla 2 non c'è continuità
    assert_eq!(g.outcome(), None);
}

#[test]
fn dieci_semimosse_senza_quattro_non_vince_il_nero() {
    let g = game(&[0, 1, 0, 1, 0, 1, 2, 2, 3, 3]);
    assert_eq!(g.cursor(), 10);
    assert_eq!(g.outcome(), None);
    assert_eq!(g.position().disc_at(1, 0), Some(Color::Black));
    assert_eq!(g.position().disc_at(0, 2), Some(Color::White));
    assert_eq!(g.position().disc_at(0, 3), None);
}

#[test]
fn quattro_del_nero_inclusa_colonna_2_riga_1() {
    let g = game(&[6, 0, 6, 1, 6, 2, 5, 4, 5, 3]);
    assert_eq!(g.cursor(), 10);
    assert_eq!(g.outcome(), Some(Outcome::Win(Color::Black)));
    for col in 0..4 { assert_eq!(g.position().disc_at(col, 0), Some(Color::Black)); }
}

#[test]
fn pareggio_a_griglia_piena() {
    let mut moves = Vec::new();
    // colonne riempite a coppie, in modo da non creare mai quattro in fila
    for (a, b) in [(0, 1), (2, 3), (4, 5)] {
        moves.extend([a, b, a, b, a, b, b, a, b, a, b, a]);
    }
    moves.extend([6; 6]);
    assert_eq!(game(&moves).outcome(), Some(Outcome::Draw));
}

#[test]
fn annulla_e_ripeti() {
    let mut g = game(&[3, 3, 4]);
    g.goto(1);
    assert_eq!(g.position().height(3), 1);
    assert!(g.play(0));
    assert_eq!(g.history(), ["4", "1"]);
}

#[test]
fn ia_vince_e_blocca() {
    assert_eq!(best(&game(&[0, 6, 1, 6, 2, 5])), Some(3));
    assert_eq!(best(&game(&[0, 6, 1, 6, 2])), Some(3));
}

#[test]
fn ia_rispetta_stop_e_nodi() {
    let start = Instant::now();
    let l = Limits { max_nodes: 5_000, ..limits(42) };
    assert!(search(&Position::default(), l, &AtomicBool::new(false)).is_some());
    let t = Thinker::start(&Game::new(), Limits { time: Duration::from_secs(60), ..limits(42) }, || {});
    std::thread::sleep(Duration::from_millis(50));
    drop(t);
    assert!(start.elapsed() < Duration::from_secs(2));
}

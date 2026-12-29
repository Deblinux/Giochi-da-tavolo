use crate::*;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

fn game(edges: &[usize]) -> Game {
    let mut g = Game::new();
    for &e in edges { assert!(g.play(e), "lato {e}"); }
    g
}

fn limits(max_depth: u32) -> Limits {
    Limits { max_depth, time: Duration::from_secs(2), max_nodes: 0, noise: 0 }
}

#[test]
fn chiusura_da_turno_extra_e_punteggio() {
    let mut g = game(&[h_edge(0, 0), h_edge(1, 0), v_edge(0, 0)]);
    assert_eq!(g.position().turn(), Color::Black);
    assert_eq!(g.position().scores(), (0, 0));
    assert!(g.play(v_edge(0, 1)));
    assert_eq!(g.position().turn(), Color::Black, "turno extra su chiusura");
    assert_eq!(g.position().scores(), (0, 1));
    assert_eq!(g.position().box_owner(0, 0), Some(Color::Black));
    assert_eq!(g.position().last_edge(), Some(v_edge(0, 1)));
    assert!(g.play(h_edge(0, 1)));
    assert_eq!(g.position().turn(), Color::White);
}

#[test]
fn un_lato_chiude_due_riquadri() {
    let g = game(&[
        h_edge(0, 0), h_edge(1, 0), v_edge(0, 0),
        h_edge(0, 1), h_edge(1, 1), v_edge(0, 2), v_edge(0, 1),
    ]);
    assert_eq!(g.position().turn(), Color::White);
    assert_eq!(g.position().scores(), (2, 0));
    assert_eq!(g.position().box_owner(0, 0), Some(Color::White));
    assert_eq!(g.position().box_owner(0, 1), Some(Color::White));
}

#[test]
fn undo_redo_e_notazione() {
    let mut g = game(&[h_edge(0, 0), h_edge(1, 0), v_edge(0, 0), v_edge(0, 1)]);
    assert_eq!(g.history(), ["H11", "H21", "V11", "V12"]);
    g.goto(2);
    assert!(!g.play(h_edge(0, 0)));
    assert!(g.play(h_edge(0, 2)));
    assert_eq!(g.cursor(), 3);
    assert_eq!(g.history(), ["H11", "H21", "H13"]);
    assert_eq!(g.position().turn(), Color::Black);
    assert_eq!(g.position().box_owner(0, 0), None);
}

#[test]
fn lati_illegali_e_fine_partita() {
    let mut g = Game::new();
    assert!(!g.play(EDGES));
    assert!(g.play(h_edge(0, 0)));
    assert!(!g.play(h_edge(0, 0)));
    loop {
        if let Some(e) = (0..EDGES).find(|&e| g.position().play(e).is_some()) {
            assert!(g.play(e));
        } else { break; }
    }
    assert!(g.position().is_over());
    assert_eq!(g.position().scores().0 + g.position().scores().1, BOX_COUNT as u8);
    assert!(g.outcome().is_some());
    assert!(!g.play(0));

    let mut draw = Position::default();
    draw.white = 8;
    draw.black = 8;
    for b in 0..BOX_COUNT { draw.boxes[b] = if b < 8 { 1 } else { 2 }; }
    assert_eq!(draw.outcome(), Some(Outcome::Draw));
}

#[test]
fn ia_chiude_e_cancellabile() {
    // al Bianco basta V12 per chiudere il riquadro (0,0)
    let g = game(&[h_edge(0, 0), h_edge(1, 0), v_edge(0, 0)]);
    assert_eq!(search(g.position(), limits(2), &AtomicBool::new(false)), Some(v_edge(0, 1)));
    let start = Instant::now();
    let l = Limits { max_nodes: 5_000, ..limits(42) };
    assert!(search(&Position::default(), l, &AtomicBool::new(false)).is_some());
    let t = Thinker::start(&Position::default(), Limits { time: Duration::from_secs(60), ..limits(42) }, || {});
    std::thread::sleep(Duration::from_millis(50));
    drop(t);
    assert!(start.elapsed() < Duration::from_secs(2));
}

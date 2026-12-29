use crate::*;

fn perft(fen: &str, depth: u32) -> u64 { Position::from_fen(fen).unwrap().perft(depth) }

fn play(game: &mut Game, moves: &str) {
    for m in moves.split_whitespace() {
        assert!(game.play_str(m), "mossa rifiutata: {m}");
    }
}

fn legal(fen: &str, uci: &str) -> bool {
    Position::from_fen(fen).unwrap().legal_moves().iter().any(|m| m.uci() == uci)
}

// Valori di riferimento: chessprogramming.org "Perft Results"
#[test]
fn perft_iniziale() { assert_eq!(perft(START_FEN, 4), 197_281); }

#[test]
fn perft_kiwipete() {
    assert_eq!(perft("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1", 3), 97_862);
}

#[test]
fn perft_finale_en_passant() {
    assert_eq!(perft("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1", 4), 43_238);
}

#[test]
fn perft_promozioni() {
    assert_eq!(perft("r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1", 3), 9_467);
    assert_eq!(perft("rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8", 3), 62_379);
}

#[test]
fn arrocco_e_caselle_attraversate() {
    let free = "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1";
    assert!(legal(free, "e1g1") && legal(free, "e1c1"));
    // Torre nera in f8: f1 è attaccata, niente arrocco corto ma quello lungo sì
    let attacked = "4kr2/8/8/8/8/8/8/R3K2R w KQ - 0 1";
    assert!(!legal(attacked, "e1g1") && legal(attacked, "e1c1"));
    // b1 attaccata non impedisce l'arrocco lungo
    assert!(legal("1r2k3/8/8/8/8/8/8/R3K3 w Q - 0 1", "e1c1"));
    // Non si arrocca sotto scacco
    assert!(!legal("4r1k1/8/8/8/8/8/8/R3K2R w KQ - 0 1", "e1g1"));
}

#[test]
fn en_passant() {
    let mut g = Game::new();
    play(&mut g, "e4 a6 e5 d5 exd6");
    assert!(g.position().piece_at(parse_square("d5").unwrap()).is_none());
}

#[test]
fn promozione() {
    let mut g = Game::from_fen("8/P6k/8/8/8/8/8/K7 w - - 0 1").unwrap();
    play(&mut g, "a8=N");
    assert_eq!(g.position().piece_at(56).unwrap().kind, Kind::Knight);
}

#[test]
fn matto_e_stallo() {
    let mut g = Game::new();
    play(&mut g, "f3 e5 g4 Qh4#");
    assert_eq!(g.outcome(), Some(Outcome::Checkmate { winner: Color::Black }));
    assert!(!g.play_str("a3"));
    let s = Game::from_fen("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1").unwrap();
    assert_eq!(s.outcome(), Some(Outcome::Stalemate));
}

#[test]
fn tripla_ripetizione() {
    let mut g = Game::new();
    play(&mut g, "Nf3 Nf6 Ng1 Ng8 Nf3 Nf6 Ng1");
    assert_eq!(g.outcome(), None);
    play(&mut g, "Ng8");
    assert_eq!(g.outcome(), Some(Outcome::Repetition));
}

#[test]
fn cinquanta_mosse() {
    let mut g = Game::from_fen("4k3/8/8/8/8/8/8/R3K3 w - - 99 80").unwrap();
    assert_eq!(g.outcome(), None);
    play(&mut g, "Ra2");
    assert_eq!(g.outcome(), Some(Outcome::FiftyMoves));
}

#[test]
fn materiale_insufficiente() {
    let check = |f: &str| Position::from_fen(f).unwrap().insufficient_material();
    assert!(check("4k3/8/8/8/8/8/8/4K3 w - - 0 1"));
    assert!(check("4k3/8/8/8/8/8/8/2B1K3 w - - 0 1"));
    assert!(check("4kb2/8/8/8/8/8/8/2B1K3 w - - 0 1")); // alfieri stesso colore
    assert!(!check("2b1k3/8/8/8/8/8/8/2B1K3 w - - 0 1")); // colori opposti
    assert!(!check("4k3/8/8/8/8/8/8/1NN1K3 w - - 0 1"));
    assert!(!check("4k3/8/8/8/8/8/4P3/4K3 w - - 0 1"));
}

#[test]
fn fen_andata_ritorno_ed_errori() {
    let f = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R b Kq - 3 12";
    assert_eq!(Position::from_fen(f).unwrap().to_fen(), f);
    for bad in ["", "8/8/8/8/8/8/8/8 w - - 0 1", "rubbish w - -", "4k3/9/8/8/8/8/8/4K3 w - - 0 1"] {
        assert!(Position::from_fen(bad).is_err(), "{bad}");
    }
}

#[test]
fn pgn_andata_ritorno() {
    let mut g = Game::new();
    play(&mut g, "e4 e5 Nf3 Nc6 Bb5 a6 Ba4 Nf6 O-O");
    let back = Game::from_pgn(&g.to_pgn()).unwrap();
    assert_eq!(back.position(), g.position());
    let annotated = Game::from_pgn("1.e4! {commento (x)} e5 (1... c5 2.Nf3) 2. Nf3 $1 *").unwrap();
    assert_eq!(annotated.len(), 3);
    assert!(Game::from_pgn("1. e5 *").is_err());
}

#[test]
fn san_con_disambiguazione() {
    let p = Position::from_fen("4k3/8/8/8/8/8/8/R4RK1 w - - 0 1").unwrap();
    assert_eq!(p.san(p.parse_move("a1c1").unwrap()), "Rac1");
}

#[test]
fn undo_redo_navigazione() {
    let mut g = Game::new();
    play(&mut g, "e4 e5 Nf3");
    g.undo();
    assert_eq!(g.cursor(), 2);
    g.redo();
    assert!(g.at_end());
    g.goto(1);
    play(&mut g, "c5");
    assert_eq!(g.san_history(), ["e4", "c5"]);
}

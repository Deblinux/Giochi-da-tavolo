use crate::*;
use chess_core::{Game, Position};
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

fn run(fen: &str, level: Level) -> SearchResult {
    let p = Position::from_fen(fen).unwrap();
    search(&p, &[p.key()], level.limits(), &AtomicBool::new(false))
}

#[test]
fn trova_matto_in_uno() {
    let r = run("6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1", Level::Medium);
    assert_eq!(r.best.unwrap().uci(), "a1a8");
    assert!(r.score > MATE - 100);
}

#[test]
fn cattura_la_donna_indifesa() {
    let r = run("4k3/8/8/3q4/8/8/3R4/4K3 w - - 0 1", Level::Medium);
    assert_eq!(r.best.unwrap().uci(), "d2d5");
}

#[test]
fn ogni_livello_gioca_mosse_legali() {
    for level in [Level::Easy, Level::Medium] {
        let g = Game::new();
        let r = search(g.position(), &g.keys(), level.limits(), &AtomicBool::new(false));
        assert!(g.position().legal_moves().contains(&r.best.unwrap()));
    }
}

#[test]
fn lo_stop_interrompe_la_ricerca() {
    let p = Position::default();
    let start = std::time::Instant::now();
    let r = search(&p, &[p.key()], Level::Hard.limits(), &AtomicBool::new(true));
    assert!(r.best.is_some());
    assert!(start.elapsed().as_secs() < 3);
}

#[test]
fn thinker_asincrono() {
    let t = Thinker::start(&Game::new(), Level::Easy.limits(), || {});
    loop {
        if let Some(r) = t.poll() {
            assert!(r.unwrap().best.is_some());
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

#[test]
fn cancellazione_attende_il_thread() {
    let limits = Limits { time: Duration::from_secs(60), threads: 4, ..Level::Hard.limits() };
    let (tx, rx) = std::sync::mpsc::channel();
    let t = Thinker::start(&Game::new(), limits, move || { let _ = tx.send(()); });
    std::thread::sleep(Duration::from_millis(100));
    let start = Instant::now();
    drop(t);
    assert!(start.elapsed() < Duration::from_secs(1));
    // se Drop ritorna, il thread è già terminato
    assert!(rx.try_recv().is_ok());
}

#[test]
fn rispetta_il_limite_di_nodi() {
    let p = Position::default();
    for threads in [1, 4] {
        let limits = Limits { max_nodes: 20_000, threads, ..Level::Hard.limits() };
        let r = search(&p, &[p.key()], limits, &AtomicBool::new(false));
        assert!(r.best.is_some());
        // margine: un blocco di controllo per ogni thread
        assert!(r.nodes <= 20_000 + 512 * threads as u64, "{}", r.nodes);
    }
}

#[test]
fn rispetta_il_budget_di_tempo() {
    let p = Position::default();
    let limits = Limits { time: Duration::from_millis(200), ..Level::Hard.limits() };
    let start = Instant::now();
    search(&p, &[p.key()], limits, &AtomicBool::new(false));
    assert!(start.elapsed() < Duration::from_secs(1));
}

#[test]
fn piu_thread_trovano_il_matto() {
    let p = Position::from_fen("6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1").unwrap();
    for threads in [1, 2, 4] {
        let limits = Limits { threads, ..Level::Medium.limits() };
        let r = search(&p, &[p.key()], limits, &AtomicBool::new(false));
        assert_eq!(r.best.unwrap().uci(), "a1a8");
    }
}

#[test]
fn il_budget_restringe_il_livello() {
    assert_eq!(clamp_threads(0), 1);
    assert!(clamp_threads(1000) <= MAX_THREADS);
    let l = Budget::old_pc().apply(Level::Hard);
    assert_eq!((l.threads, l.max_nodes, l.time), (1, 300_000, Duration::from_secs(2)));
    assert_eq!(Budget::old_pc().apply(Level::Easy).time, Duration::from_millis(500));
}

/// Finto motore UCI scritto in shell: registra il proprio PID e i comandi ricevuti.
struct Fake {
    dir: std::path::PathBuf,
}

impl Fake {
    fn new(name: &str, on_go: &str) -> Fake {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("uci-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let script = format!(
            "#!/bin/sh\necho $$ > {d}/pid\nwhile read -r line; do\n  echo \"$line\" >> {d}/log\n  case \"$line\" in\n    uci) echo uciok;;\n    isready) echo readyok;;\n    go*) {on_go};;\n    quit) exit 0;;\n  esac\ndone\n",
            d = dir.display()
        );
        let path = dir.join("engine");
        std::fs::write(&path, script).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        Fake { dir }
    }
    fn path(&self) -> std::path::PathBuf { self.dir.join("engine") }
    fn read(&self, file: &str) -> String { std::fs::read_to_string(self.dir.join(file)).unwrap_or_default() }
    /// Vero se il processo non esiste più (nemmeno come zombie).
    fn gone(&self) -> bool { !std::path::Path::new(&format!("/proc/{}", self.read("pid").trim())).exists() }
}

impl Drop for Fake {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.dir); }
}

fn wait(t: &Thinker) -> Result<SearchResult, String> {
    let start = Instant::now();
    loop {
        if let Some(r) = t.poll() { return r; }
        assert!(start.elapsed() < Duration::from_secs(20));
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn uci_mappa_i_livelli_e_il_pc_datato_restringe() {
    let normal = |l| UciSettings::for_level(l, Budget::default().apply(l), false);
    assert!(normal(Level::Easy).options().contains(&"setoption name UCI_Elo value 1320".to_string()));
    assert!(normal(Level::Medium).options().contains(&"setoption name UCI_Elo value 1900".to_string()));
    let hard = normal(Level::Hard).options();
    assert!(hard.contains(&"setoption name UCI_LimitStrength value false".to_string()));
    assert!(hard.contains(&"setoption name Skill Level value 20".to_string()));
    for level in Level::ALL {
        let old = UciSettings::for_level(level, Budget::old_pc().apply(level), true);
        assert_eq!((old.threads, old.hash_mb, old.nodes), (1, 8, 300_000));
        assert!(old.movetime <= normal(level).movetime && old.movetime <= Duration::from_secs(2));
    }
}

#[test]
fn uci_gioca_e_chiude_il_processo() {
    let fake = Fake::new("ok", "echo 'info depth 7 score cp 31 nodes 99 pv e2e4 e7e5'; echo 'bestmove e2e4'");
    let settings = UciSettings::for_level(Level::Easy, Level::Easy.limits(), false);
    let t = Thinker::start_uci(&Game::new(), fake.path(), settings, || {});
    let r = wait(&t).unwrap();
    assert_eq!((r.best.unwrap().uci().as_str(), r.depth, r.score, r.pv.len()), ("e2e4", 7, 31, 2));
    drop(t);
    assert!(fake.gone());
    let log = fake.read("log");
    for expected in ["uci", "isready", "position fen rnbqkbnr", "go movetime 300", "quit"] {
        assert!(log.contains(expected), "manca {expected} in {log}");
    }
}

#[test]
fn uci_annullato_non_lascia_processi() {
    let fake = Fake::new("hang", ":");
    let settings = UciSettings::for_level(Level::Hard, Level::Hard.limits(), false);
    let t = Thinker::start_uci(&Game::new(), fake.path(), settings, || {});
    while !fake.read("log").contains("go ") { std::thread::sleep(Duration::from_millis(5)); }
    let start = Instant::now();
    drop(t);
    assert!(start.elapsed() < Duration::from_secs(1));
    assert!(fake.gone());
    assert!(fake.read("log").contains("stop\nquit"));
}

#[test]
fn uci_binario_mancante_o_guasto() {
    assert_eq!(find_stockfish("/percorso/che/non/esiste"), None);
    let settings = UciSettings::for_level(Level::Easy, Level::Easy.limits(), false);
    let t = Thinker::start_uci(&Game::new(), "/non/esiste".into(), settings.clone(), || {});
    assert!(wait(&t).is_err());
    let t = Thinker::start_uci(&Game::new(), "/bin/true".into(), settings, || {});
    assert!(wait(&t).is_err());
}

/// Richiede un vero Stockfish: `cargo test --offline -p chess-ai -- --ignored`
#[test]
#[ignore]
fn stockfish_reale() {
    let path = find_stockfish("").expect("Stockfish non trovato");
    let game = Game::from_fen("6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1").unwrap();
    for level in Level::ALL {
        let settings = UciSettings::for_level(level, Budget::old_pc().apply(level), true);
        let t = Thinker::start_uci(&game, path.clone(), settings, || {});
        let r = wait(&t).unwrap();
        assert!(game.position().legal_moves().contains(&r.best.unwrap()));
        if level == Level::Hard { assert_eq!(r.best.unwrap().uci(), "a1a8"); }
    }
}

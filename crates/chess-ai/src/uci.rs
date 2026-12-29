//! Client UCI per un motore esterno facoltativo (Stockfish).
//!
//! Ogni ricerca avvia un processo, lo interroga e lo chiude: a motore fermo
//! non resta alcun sottoprocesso in memoria.
use crate::{Level, Limits, SearchResult, MATE};
use chess_core::{Move, Position};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

const HANDSHAKE: Duration = Duration::from_secs(15);
/// Attesa dopo `quit` prima di terminare il processo con la forza.
const QUIT_GRACE: Duration = Duration::from_millis(600);

const STANDARD_PATHS: [&str; 3] = ["/usr/games/stockfish", "/usr/bin/stockfish", "/usr/local/bin/stockfish"];

fn is_executable(p: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    p.metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

/// Cerca Stockfish. Un percorso indicato dall'utente è l'unico provato; altrimenti
/// `STOCKFISH_PATH`, le posizioni standard e infine il `PATH`. Non installa nulla.
pub fn find_stockfish(custom: &str) -> Option<PathBuf> {
    let custom = custom.trim();
    if !custom.is_empty() {
        return Some(PathBuf::from(custom)).filter(|p| is_executable(p));
    }
    let env = std::env::var_os("STOCKFISH_PATH").map(PathBuf::from);
    let path = std::env::var_os("PATH").unwrap_or_default();
    env.into_iter()
        .chain(STANDARD_PATHS.iter().map(PathBuf::from))
        .chain(std::env::split_paths(&path).map(|d| d.join("stockfish")))
        .find(|p| is_executable(p))
}

/// Opzioni e limiti inviati al motore.
#[derive(Clone, Debug, PartialEq)]
pub struct UciSettings {
    pub threads: usize,
    pub hash_mb: u32,
    /// `Some(elo)` attiva `UCI_LimitStrength`.
    pub elo: Option<u32>,
    pub movetime: Duration,
    /// 0 = nessun limite.
    pub nodes: u64,
}

impl UciSettings {
    /// `limits` (già ristretti dal budget) può solo abbassare tempo, nodi e thread.
    pub fn for_level(level: Level, limits: Limits, old_pc: bool) -> UciSettings {
        let (elo, ms) = match level {
            Level::Easy => (Some(1320), 300),
            Level::Medium => (Some(1900), 1000),
            Level::Hard => (None, 5000),
        };
        UciSettings {
            threads: if old_pc { 1 } else { limits.threads },
            hash_mb: if old_pc { 8 } else { 64 },
            elo,
            movetime: Duration::from_millis(ms).min(limits.time),
            nodes: limits.max_nodes,
        }
    }

    pub fn options(&self) -> Vec<String> {
        let opt = |n: &str, v: String| format!("setoption name {n} value {v}");
        let mut v = vec![
            opt("Threads", self.threads.to_string()),
            opt("Hash", self.hash_mb.to_string()),
            opt("UCI_LimitStrength", self.elo.is_some().to_string()),
        ];
        match self.elo {
            Some(e) => v.push(opt("UCI_Elo", e.to_string())),
            None => v.push(opt("Skill Level", "20".into())),
        }
        v
    }

    pub fn go_command(&self) -> String {
        let mut s = format!("go movetime {}", self.movetime.as_millis());
        if self.nodes > 0 {
            s += &format!(" nodes {}", self.nodes);
        }
        s
    }
}

/// Posizione da analizzare: FEN iniziale e mosse giocate (per le ripetizioni).
pub(crate) struct Request {
    pub start_fen: String,
    pub moves: Vec<Move>,
    pub position: Position,
}

/// Il processo del motore: alla distruzione riceve `quit` e viene sempre atteso.
struct Process {
    child: Child,
    stdin: ChildStdin,
    lines: Receiver<String>,
}

impl Process {
    fn spawn(path: &Path) -> Result<Process, String> {
        let mut tries = 0;
        let mut child = loop {
            match Command::new(path).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() {
                Ok(c) => break c,
                // "text file busy": file appena scritto, si riprova
                Err(e) if e.raw_os_error() == Some(26) && tries < 50 => {
                    tries += 1;
                    thread::sleep(Duration::from_millis(10));
                }
                Err(e) => return Err(format!("avvio fallito: {e}")),
            }
        };
        let stdin = child.stdin.take().expect("stdin richiesto");
        let stdout = child.stdout.take().expect("stdout richiesto");
        let (tx, lines) = channel();
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
        Ok(Process { child, stdin, lines })
    }

    fn send(&mut self, command: &str) -> Result<(), String> {
        writeln!(self.stdin, "{command}").map_err(|e| format!("motore chiuso: {e}"))
    }

    /// Legge finché una riga inizia con `prefix`; `Ok(None)` se è stato chiesto lo stop.
    fn wait_for(
        &mut self,
        prefix: &str,
        timeout: Duration,
        stop: &AtomicBool,
        mut each: impl FnMut(&str),
    ) -> Result<Option<String>, String> {
        let deadline = Instant::now() + timeout;
        loop {
            if stop.load(Ordering::Relaxed) {
                return Ok(None);
            }
            match self.lines.recv_timeout(Duration::from_millis(20)) {
                Ok(l) if l.starts_with(prefix) => return Ok(Some(l)),
                Ok(l) => each(&l),
                Err(RecvTimeoutError::Timeout) if Instant::now() < deadline => {}
                Err(RecvTimeoutError::Timeout) => return Err(format!("nessuna risposta ({prefix})")),
                Err(RecvTimeoutError::Disconnected) => return Err("il motore si è chiuso".into()),
            }
        }
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.send("stop");
        let _ = self.send("quit");
        let deadline = Instant::now() + QUIT_GRACE;
        while Instant::now() < deadline {
            if matches!(self.child.try_wait(), Ok(Some(_))) {
                return;
            }
            thread::sleep(Duration::from_millis(5));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Ricava profondità, punteggio, nodi e linea da una riga `info`.
pub(crate) fn parse_info(line: &str, root: &Position, result: &mut SearchResult) {
    let mut words = line.split_whitespace();
    // le righe con solo un limite (upperbound/lowerbound) non aggiornano il risultato
    if words.next() != Some("info") || line.contains("bound") || !line.contains(" score ") {
        return;
    }
    while let Some(word) = words.next() {
        match word {
            "depth" => result.depth = words.next().and_then(|v| v.parse().ok()).unwrap_or(result.depth),
            "nodes" => result.nodes = words.next().and_then(|v| v.parse().ok()).unwrap_or(result.nodes),
            "score" => {
                let kind = words.next();
                let Some(v) = words.next().and_then(|v| v.parse::<i32>().ok()) else { continue };
                match kind {
                    Some("cp") => result.score = v,
                    Some("mate") if v > 0 => result.score = MATE - (2 * v - 1),
                    Some("mate") => result.score = -MATE - 2 * v,
                    _ => {}
                }
            }
            "pv" => {
                let mut p = *root;
                result.pv.clear();
                for text in words.by_ref() {
                    let Some(m) = p.parse_move(text) else { break };
                    result.pv.push(m);
                    p = p.make_move(m);
                }
            }
            _ => {}
        }
    }
}

/// Una ricerca completa. `Ok` con `best == None` se annullata.
pub(crate) fn run(path: &Path, settings: &UciSettings, request: &Request, stop: &AtomicBool) -> Result<SearchResult, String> {
    let mut result = SearchResult { best: None, score: 0, depth: 0, nodes: 0, pv: Vec::new() };
    let mut engine = Process::spawn(path)?;
    engine.send("uci")?;
    if engine.wait_for("uciok", HANDSHAKE, stop, |_| {})?.is_none() {
        return Ok(result);
    }
    for option in settings.options() {
        engine.send(&option)?;
    }
    engine.send("ucinewgame")?;
    engine.send("isready")?;
    if engine.wait_for("readyok", HANDSHAKE, stop, |_| {})?.is_none() {
        return Ok(result);
    }
    let mut position = format!("position fen {}", request.start_fen);
    if !request.moves.is_empty() {
        position += " moves";
        for m in &request.moves {
            position += " ";
            position += &m.uci();
        }
    }
    engine.send(&position)?;
    engine.send(&settings.go_command())?;
    let root = request.position;
    let timeout = settings.movetime + Duration::from_secs(10);
    let Some(line) = engine.wait_for("bestmove", timeout, stop, |l| parse_info(l, &root, &mut result))? else {
        return Ok(result);
    };
    let text = line.split_whitespace().nth(1).unwrap_or("");
    let best = root.parse_move(text).ok_or_else(|| format!("mossa non valida dal motore: {text}"))?;
    result.best = Some(best);
    if result.pv.first() != Some(&best) {
        result.pv = vec![best];
    }
    Ok(result)
}

use crate::eval::{evaluate, VALUE};
use crate::uci::{self, UciSettings};
use chess_core::{Game, Kind, Move, Position};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, Ordering};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const MATE: i32 = 30_000;
const INF: i32 = 32_000;
const MAX_PLY: usize = 64;
/// Limite superiore ai thread di ricerca.
pub const MAX_THREADS: usize = 8;
/// Ogni quanti nodi si controllano stop e orologio.
const CHECK_EVERY: u64 = 512;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level { Easy, Medium, Hard }

impl Level {
    pub const ALL: [Level; 3] = [Level::Easy, Level::Medium, Level::Hard];

    pub fn name(self) -> &'static str {
        match self {
            Level::Easy => "Facile",
            Level::Medium => "Medio",
            Level::Hard => "Difficile",
        }
    }

    /// Limiti del motore interno.
    pub fn limits(self) -> Limits {
        let (max_depth, ms, noise) = match self {
            Level::Easy => (1, 500, 180),
            Level::Medium => (5, 2500, 20),
            Level::Hard => (32, 6000, 0),
        };
        Limits { max_depth, time: Duration::from_millis(ms), max_nodes: 0, noise, threads: 1, tt_bits: 18 }
    }
}

/// Limiti effettivi di una ricerca.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limits {
    pub max_depth: u32,
    pub time: Duration,
    /// 0 = nessun limite.
    pub max_nodes: u64,
    /// Rumore in centipedoni.
    pub noise: i32,
    pub threads: usize,
    /// La tabella di trasposizione di ogni thread ha 2^tt_bits voci.
    pub tt_bits: u32,
}

/// Risorse concesse dall'utente: possono solo restringere quelle del livello.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Budget {
    pub threads: usize,
    pub max_time: Duration,
    /// 0 = nessun limite.
    pub max_nodes: u64,
    pub tt_bits: u32,
}

impl Default for Budget {
    fn default() -> Self {
        Budget { threads: 1, max_time: Duration::from_secs(6), max_nodes: 0, tt_bits: 18 }
    }
}

impl Budget {
    /// Profilo per macchine datate.
    pub fn old_pc() -> Self {
        Budget { threads: 1, max_time: Duration::from_secs(2), max_nodes: 300_000, tt_bits: 15 }
    }

    pub fn apply(self, level: Level) -> Limits {
        let l = level.limits();
        Limits {
            time: l.time.min(self.max_time),
            max_nodes: self.max_nodes,
            threads: clamp_threads(self.threads),
            tt_bits: self.tt_bits.clamp(10, 20),
            ..l
        }
    }
}

/// Riporta il numero richiesto tra 1 e i core disponibili (massimo MAX_THREADS).
pub fn clamp_threads(n: usize) -> usize {
    let cores = thread::available_parallelism().map_or(1, |c| c.get());
    n.clamp(1, cores.min(MAX_THREADS))
}

#[derive(Clone, Debug)]
pub struct SearchResult {
    pub best: Option<Move>,
    /// Centipedoni dal punto di vista di chi ha il tratto.
    pub score: i32,
    pub depth: u32,
    pub nodes: u64,
    pub pv: Vec<Move>,
}

#[derive(Clone, Copy)]
enum Bound { Exact, Lower, Upper }

#[derive(Clone, Copy)]
struct Entry { key: u64, depth: i32, score: i32, bound: Bound, best: Option<Move> }

struct Searcher<'a> {
    stop: &'a AtomicBool,
    deadline: Instant,
    max_nodes: u64,
    /// nodi di tutti i thread, aggiornato a blocchi
    shared_nodes: &'a AtomicU64,
    unflushed: u64,
    nodes: u64,
    aborted: bool,
    can_abort: bool,
    path: Vec<u64>,
    tt: Vec<Option<Entry>>,
    killers: [[Option<Move>; 2]; MAX_PLY],
    history: Vec<i32>,
}

impl Searcher<'_> {
    fn should_stop(&mut self) -> bool {
        if self.aborted { return true; }
        self.nodes += 1;
        self.unflushed += 1;
        // con un solo thread il limite di nodi è esatto
        if self.can_abort && self.max_nodes > 0
            && self.shared_nodes.load(Ordering::Relaxed) + self.unflushed > self.max_nodes
        {
            self.aborted = true;
        }
        if self.unflushed >= CHECK_EVERY {
            self.shared_nodes.fetch_add(self.unflushed, Ordering::Relaxed);
            self.unflushed = 0;
            if self.stop.load(Ordering::Relaxed) || (self.can_abort && Instant::now() >= self.deadline) {
                self.aborted = true;
            }
        }
        self.aborted
    }

    fn order(&self, p: &Position, moves: &mut [Move], first: Option<Move>, ply: usize) {
        moves.sort_by_cached_key(|&m| {
            let mut s = 0;
            if Some(m) == first {
                s = 1_000_000;
            } else if p.is_capture(m) {
                let victim = p.piece_at(m.to).map_or(100, |v| VALUE[v.kind as usize]);
                let attacker = p.piece_at(m.from).map_or(0, |a| a.kind as i32);
                s = 100_000 + victim * 10 - attacker;
            } else if m.promotion == Some(Kind::Queen) {
                s = 90_000;
            } else if self.killers[ply.min(MAX_PLY - 1)].contains(&Some(m)) {
                s = 80_000;
            } else {
                s += self.history[m.from as usize * 64 + m.to as usize].min(70_000);
            }
            -s
        });
    }

    /// Prosegue solo catture e promozioni per evitare l'effetto orizzonte.
    fn quiesce(&mut self, p: &Position, mut alpha: i32, beta: i32, ply: usize) -> i32 {
        if self.should_stop() { return 0; }
        let stand = evaluate(p);
        if stand >= beta || ply >= MAX_PLY { return stand; }
        alpha = alpha.max(stand);
        let mut moves = p.legal_moves();
        moves.retain(|&m| p.is_capture(m) || m.promotion == Some(Kind::Queen));
        self.order(p, &mut moves, None, ply);
        for m in moves {
            let score = -self.quiesce(&p.make_move(m), -beta, -alpha, ply + 1);
            if self.aborted { return 0; }
            if score >= beta { return score; }
            alpha = alpha.max(score);
        }
        alpha
    }

    fn negamax(&mut self, p: &Position, mut depth: i32, mut alpha: i32, beta: i32, ply: usize, null_ok: bool) -> i32 {
        if self.should_stop() { return 0; }
        let key = p.key();
        if p.halfmove_clock() >= 100 || p.insufficient_material() || self.path.contains(&key) {
            // lo scacco matto prevale sulla regola delle 50 mosse
            if p.in_check() && p.legal_moves().is_empty() { return -MATE + ply as i32; }
            return 0;
        }
        let check = p.in_check();
        if check { depth += 1; }
        if depth <= 0 || ply >= MAX_PLY { return self.quiesce(p, alpha, beta, ply); }

        let slot = key as usize % self.tt.len();
        let mut tt_move = None;
        if let Some(e) = self.tt[slot].filter(|e| e.key == key) {
            tt_move = e.best;
            if e.depth >= depth && e.score.abs() < MATE - 1000 {
                match e.bound {
                    Bound::Exact => return e.score,
                    Bound::Lower if e.score >= beta => return e.score,
                    Bound::Upper if e.score <= alpha => return e.score,
                    _ => {}
                }
            }
        }

        // Mossa nulla: esclusa nei finali di soli pedoni (zugzwang)
        let has_pieces = (0..64).any(|s| p.piece_at(s).is_some_and(|x| {
            x.color == p.side_to_move() && !matches!(x.kind, Kind::Pawn | Kind::King)
        }));
        if null_ok && !check && depth >= 3 && has_pieces && beta.abs() < MATE - 1000 {
            let score = -self.negamax(&p.pass(), depth - 3, -beta, -beta + 1, ply + 1, false);
            if self.aborted { return 0; }
            if score >= beta { return beta; }
        }

        let mut moves = p.legal_moves();
        if moves.is_empty() {
            return if check { -MATE + ply as i32 } else { 0 };
        }
        self.order(p, &mut moves, tt_move, ply);
        let original = alpha;
        let mut best = -INF;
        let mut best_move = None;
        self.path.push(key);
        for (i, m) in moves.into_iter().enumerate() {
            let next = p.make_move(m);
            // prima mossa a finestra piena, le altre a finestra nulla
            let mut score = if i == 0 {
                -self.negamax(&next, depth - 1, -beta, -alpha, ply + 1, true)
            } else {
                -self.negamax(&next, depth - 1, -alpha - 1, -alpha, ply + 1, true)
            };
            if i > 0 && score > alpha && score < beta {
                score = -self.negamax(&next, depth - 1, -beta, -alpha, ply + 1, true);
            }
            if self.aborted { break; }
            if score > best { best = score; best_move = Some(m); }
            alpha = alpha.max(score);
            if alpha >= beta {
                if !p.is_capture(m) {
                    let k = &mut self.killers[ply];
                    if k[0] != Some(m) { k[1] = k[0]; k[0] = Some(m); }
                    self.history[m.from as usize * 64 + m.to as usize] += depth * depth;
                }
                break;
            }
        }
        self.path.pop();
        if self.aborted { return 0; }
        let bound = if best <= original { Bound::Upper } else if best >= beta { Bound::Lower } else { Bound::Exact };
        self.tt[slot] = Some(Entry { key, depth, score: best, bound, best: best_move });
        best
    }

    /// Cerca le mosse di radice assegnate a questo thread.
    /// Restituisce (indice, punteggio, esatto).
    fn root_moves(&mut self, root: &Position, moves: &[(usize, Move)], depth: i32, alpha: &AtomicI32, full: bool)
        -> Vec<(usize, i32, bool)>
    {
        let mut out = Vec::with_capacity(moves.len());
        for &(i, m) in moves {
            let window = if full { -INF } else { alpha.load(Ordering::Relaxed) };
            let score = -self.negamax(&root.make_move(m), depth - 1, -INF, -window, 1, true);
            if self.aborted { break; }
            alpha.fetch_max(score, Ordering::Relaxed);
            // un punteggio <= window è solo un limite superiore
            out.push((i, score, score > window));
        }
        out
    }

    fn principal_variation(&self, root: &Position, first: Move, max: u32) -> Vec<Move> {
        let mut pv = vec![first];
        let mut p = root.make_move(first);
        while pv.len() < max as usize {
            let key = p.key();
            let Some(m) = self.tt[key as usize % self.tt.len()].filter(|e| e.key == key).and_then(|e| e.best) else { break };
            if !p.legal_moves().contains(&m) { break; }
            pv.push(m);
            p = p.make_move(m);
        }
        pv
    }
}

fn random(seed: &mut u64, range: i32) -> i32 {
    if range == 0 { return 0; }
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    (*seed % (2 * range as u64 + 1)) as i32 - range
}

/// Ricerca sincrona. `history` sono le chiavi delle posizioni della partita
/// (l'ultima è quella attuale), usate per riconoscere le ripetizioni.
/// Con `threads == 1` non viene creato alcun thread aggiuntivo.
pub fn search(root: &Position, history: &[u64], limits: Limits, stop: &AtomicBool) -> SearchResult {
    let Limits { max_depth, time, max_nodes, noise, threads, tt_bits } = limits;
    let mut moves = root.legal_moves();
    let mut result = SearchResult { best: moves.first().copied(), score: 0, depth: 0, nodes: 0, pv: Vec::new() };
    if moves.is_empty() {
        result.score = if root.in_check() { -MATE } else { 0 };
        return result;
    }
    let shared_nodes = AtomicU64::new(0);
    let deadline = Instant::now() + time;
    let mut path = history[..history.len().saturating_sub(1)].to_vec();
    path.push(root.key());
    let mut workers: Vec<Searcher> = (0..threads.clamp(1, MAX_THREADS).min(moves.len()))
        .map(|_| Searcher {
            stop,
            deadline,
            max_nodes,
            shared_nodes: &shared_nodes,
            unflushed: 0,
            nodes: 0,
            aborted: false,
            can_abort: false,
            path: path.clone(),
            tt: vec![None; 1 << tt_bits],
            killers: [[None; 2]; MAX_PLY],
            history: vec![0; 4096],
        })
        .collect();
    workers[0].order(root, &mut moves, None, 0);
    let mut seed = SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64) | 1;

    for depth in 1..=max_depth {
        // la profondità 1 si completa sempre (salvo stop), così c'è una mossa sensata
        workers.iter_mut().for_each(|w| w.can_abort = depth > 1);
        let alpha = AtomicI32::new(-INF);
        let count = workers.len();
        let mut jobs: Vec<Vec<(usize, Move)>> = vec![Vec::new(); count];
        for (i, &m) in moves.iter().enumerate() {
            jobs[i % count].push((i, m));
        }
        // con il rumore servono punteggi esatti per ogni mossa
        let (d, full) = (depth as i32, noise > 0);
        let mut scored = if count == 1 {
            workers[0].root_moves(root, &jobs[0], d, &alpha, full)
        } else {
            thread::scope(|scope| {
                let handles: Vec<_> = workers.iter_mut().zip(&jobs)
                    .map(|(w, job)| { let alpha = &alpha; scope.spawn(move || w.root_moves(root, job, d, alpha, full)) })
                    .collect();
                handles.into_iter().flat_map(|h| h.join().expect("thread di ricerca")).collect()
            })
        };
        // iterazione interrotta: si tiene il risultato della precedente
        if workers.iter().any(|w| w.aborted) || scored.len() < moves.len() { break; }
        scored.sort_by_key(|s| s.0);
        let mut best = 0;
        let mut best_score = -INF;
        let mut best_noisy = -INF;
        for &(i, score, exact) in &scored {
            if !exact { continue; }
            // i matti non vengono "dimenticati" per colpa del rumore
            let noisy = score + if score.abs() > MATE - 1000 { 0 } else { random(&mut seed, noise) };
            if noisy > best_noisy { best_noisy = noisy; best = i; best_score = score; }
        }
        let chosen = moves[best];
        result.best = Some(chosen);
        result.score = best_score;
        result.depth = depth;
        result.pv = workers[best % count].principal_variation(root, chosen, depth);
        // la mossa migliore si cerca per prima all'iterazione successiva
        moves.sort_by_key(|&m| m != chosen);
        if best_score.abs() > MATE - 1000 || moves.len() == 1 && max_depth > 5 { break; }
        if Instant::now() >= deadline || stop.load(Ordering::Relaxed) { break; }
    }
    result.nodes = workers.iter().map(|w| w.nodes).sum();
    result
}

/// Ricerca in un thread separato: la UI viene svegliata al termine.
/// Lasciando cadere il valore la ricerca si ferma e il thread viene atteso.
pub struct Thinker {
    rx: Receiver<Result<SearchResult, String>>,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl Thinker {
    pub fn start(game: &Game, limits: Limits, wake: impl FnOnce() + Send + 'static) -> Thinker {
        let (tx, rx) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let root = *game.position();
        let history = game.keys();
        let handle = thread::spawn(move || {
            let _ = tx.send(Ok(search(&root, &history, limits, &flag)));
            wake();
        });
        Thinker { rx, stop, handle: Some(handle) }
    }

    /// Come `start`, ma la mossa la sceglie un motore UCI esterno.
    pub fn start_uci(game: &Game, path: PathBuf, settings: UciSettings, wake: impl FnOnce() + Send + 'static) -> Thinker {
        let (tx, rx) = channel();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let request = uci::Request {
            start_fen: game.start_position().to_fen(),
            moves: game.played_moves().to_vec(),
            position: *game.position(),
        };
        let handle = thread::spawn(move || {
            let _ = tx.send(uci::run(&path, &settings, &request, &flag));
            wake();
        });
        Thinker { rx, stop, handle: Some(handle) }
    }

    /// `None` finché il motore sta pensando.
    pub fn poll(&self) -> Option<Result<SearchResult, String>> {
        match self.rx.try_recv() {
            Ok(r) => Some(r),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err("il motore si è interrotto".into())),
        }
    }
}

impl Drop for Thinker {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

use std::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

pub const PITS: usize = 12;
pub const INITIAL_SEEDS: u8 = 4;
pub const WIN_SEEDS: u8 = 25;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Color {
    South,
    North,
}

impl Color {
    pub fn opposite(self) -> Self {
        match self {
            Color::South => Color::North,
            Color::North => Color::South,
        }
    }

    pub fn owns_pit(self, pit: usize) -> bool {
        match self {
            Color::South => pit < 6,
            Color::North => (6..12).contains(&pit),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Win(Color),
    Draw,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Position {
    pub pits: [u8; PITS],
    pub score_south: u8,
    pub score_north: u8,
    pub turn: Color,
    pub moves_without_capture: u16,
}

impl Default for Position {
    fn default() -> Self {
        Self {
            pits: [INITIAL_SEEDS; PITS],
            score_south: 0,
            score_north: 0,
            turn: Color::South,
            moves_without_capture: 0,
        }
    }
}

impl Position {
    pub fn score(&self, c: Color) -> u8 {
        if c == Color::South { self.score_south } else { self.score_north }
    }

    fn opp_has_seeds(&self, opp: Color) -> bool {
        (0..PITS).any(|i| opp.owns_pit(i) && self.pits[i] > 0)
    }

    fn simulate_sow_unchecked(&self, pit: usize) -> Option<(Self, bool)> {
        if !self.turn.owns_pit(pit) || self.pits[pit] == 0 {
            return None;
        }
        let mut next = *self;
        let mut seeds = next.pits[pit];
        next.pits[pit] = 0;

        let mut cur = pit;
        while seeds > 0 {
            cur = (cur + 1) % PITS;
            if cur == pit {
                continue;
            }
            next.pits[cur] += 1;
            seeds -= 1;
        }

        let opp = self.turn.opposite();
        let mut captured: u8 = 0;
        if opp.owns_pit(cur) {
            let mut probe = cur;
            let mut trial = next;
            let mut gained: u8 = 0;
            while opp.owns_pit(probe) && (trial.pits[probe] == 2 || trial.pits[probe] == 3) {
                gained += trial.pits[probe];
                trial.pits[probe] = 0;
                if probe == 0 { break; }
                probe -= 1;
            }
            if gained > 0 && trial.opp_has_seeds(opp) {
                next = trial;
                captured = gained;
            }
        }

        if self.turn == Color::South {
            next.score_south = next.score_south.saturating_add(captured);
        } else {
            next.score_north = next.score_north.saturating_add(captured);
        }

        if captured > 0 {
            next.moves_without_capture = 0;
        } else {
            next.moves_without_capture = next.moves_without_capture.saturating_add(1);
        }

        next.turn = opp;
        Some((next, captured > 0))
    }

    fn has_legal_moves(&self) -> bool {
        let opp = self.turn.opposite();
        let opp_empty = !self.opp_has_seeds(opp);
        for pit in 0..PITS {
            if !self.turn.owns_pit(pit) || self.pits[pit] == 0 {
                continue;
            }
            let Some((next, _)) = self.simulate_sow_unchecked(pit) else { continue };
            if !opp_empty || next.opp_has_seeds(opp) {
                return true;
            }
        }
        false
    }

    pub fn outcome(&self) -> Option<Outcome> {
        if self.score_south >= WIN_SEEDS {
            Some(Outcome::Win(Color::South))
        } else if self.score_north >= WIN_SEEDS {
            Some(Outcome::Win(Color::North))
        } else if self.score_south == 24 && self.score_north == 24 {
            Some(Outcome::Draw)
        } else if self.moves_without_capture >= 100 || !self.has_legal_moves() {
            // i semi rimasti vanno a chi li ha nel proprio campo
            let south = self.score_south + self.pits[..6].iter().sum::<u8>();
            let north = self.score_north + self.pits[6..].iter().sum::<u8>();
            Some(match south.cmp(&north) {
                std::cmp::Ordering::Greater => Outcome::Win(Color::South),
                std::cmp::Ordering::Less => Outcome::Win(Color::North),
                std::cmp::Ordering::Equal => Outcome::Draw,
            })
        } else {
            None
        }
    }

    fn simulate_sow(&self, pit: usize) -> Option<(Self, bool)> {
        if self.outcome().is_some() {
            return None;
        }
        self.simulate_sow_unchecked(pit)
    }

    pub fn legal_moves(&self) -> Vec<usize> {
        if self.outcome().is_some() {
            return Vec::new();
        }
        let opp = self.turn.opposite();
        let opp_empty = !self.opp_has_seeds(opp);
        let mut moves = Vec::new();

        for pit in 0..PITS {
            if !self.turn.owns_pit(pit) || self.pits[pit] == 0 {
                continue;
            }
            let Some((next, _)) = self.simulate_sow_unchecked(pit) else { continue };
            if !opp_empty || next.opp_has_seeds(opp) {
                moves.push(pit);
            }
        }
        moves
    }

    pub fn apply_move(&self, pit: usize) -> Option<Self> {
        if !self.legal_moves().contains(&pit) {
            return None;
        }
        self.simulate_sow(pit).map(|(next, _)| next)
    }

    pub fn evaluate(&self, perspective: Color) -> i32 {
        let my_score = self.score(perspective) as i32;
        let opp_score = self.score(perspective.opposite()) as i32;
        let my_pits: i32 = (0..PITS).filter(|&i| perspective.owns_pit(i)).map(|i| self.pits[i] as i32).sum();
        let opp_pits: i32 = (0..PITS).filter(|&i| perspective.opposite().owns_pit(i)).map(|i| self.pits[i] as i32).sum();
        (my_score - opp_score) * 20 + (my_pits - opp_pits)
    }
}

#[derive(Clone, Debug)]
pub struct Game {
    history_pos: Vec<Position>,
    notation: Vec<String>,
    cursor: usize,
}

impl Default for Game {
    fn default() -> Self {
        Self {
            history_pos: vec![Position::default()],
            notation: Vec::new(),
            cursor: 0,
        }
    }
}

impl Game {
    pub fn position(&self) -> &Position { &self.history_pos[self.cursor] }
    pub fn outcome(&self) -> Option<Outcome> { self.position().outcome() }
    pub fn history(&self) -> &[String] { &self.notation }
    pub fn cursor(&self) -> usize { self.cursor }

    pub fn goto(&mut self, ply: usize) {
        if ply < self.history_pos.len() {
            self.cursor = ply;
        }
    }

    pub fn play_move(&mut self, pit: usize) -> bool {
        let prev = *self.position();
        let Some(next) = prev.apply_move(pit) else { return false };
        self.history_pos.truncate(self.cursor + 1);
        self.notation.truncate(self.cursor);

        let side_ch = if prev.turn == Color::South { "S" } else { "N" };
        let pit_label = if pit < 6 { pit + 1 } else { pit - 5 };
        let gained = next.score(prev.turn).saturating_sub(prev.score(prev.turn));
        if gained > 0 {
            self.notation.push(format!("{side_ch} {pit_label} (+{gained})"));
        } else {
            self.notation.push(format!("{side_ch} {pit_label}"));
        }
        self.history_pos.push(next);
        self.cursor += 1;
        true
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub depth: u8,
    pub time: Duration,
    pub max_nodes: u64,
}

fn alpha_beta(
    pos: &Position,
    depth: u8,
    mut alpha: i32,
    mut beta: i32,
    root_color: Color,
    deadline: Instant,
    nodes: &mut u64,
    max_nodes: u64,
    stop: &AtomicBool,
) -> i32 {
    *nodes += 1;
    if stop.load(AtomicOrdering::Relaxed)
        || Instant::now() >= deadline
        || (max_nodes > 0 && *nodes >= max_nodes)
    {
        return pos.evaluate(root_color);
    }
    if depth == 0 || pos.outcome().is_some() {
        return pos.evaluate(root_color);
    }
    let moves = pos.legal_moves();
    if moves.is_empty() {
        return pos.evaluate(root_color);
    }

    let maximizing = pos.turn == root_color;
    if maximizing {
        let mut val = i32::MIN + 1;
        for m in moves {
            let Some(next) = pos.apply_move(m) else { continue };
            val = val.max(alpha_beta(&next, depth - 1, alpha, beta, root_color, deadline, nodes, max_nodes, stop));
            alpha = alpha.max(val);
            if alpha >= beta { break; }
        }
        val
    } else {
        let mut val = i32::MAX - 1;
        for m in moves {
            let Some(next) = pos.apply_move(m) else { continue };
            val = val.min(alpha_beta(&next, depth - 1, alpha, beta, root_color, deadline, nodes, max_nodes, stop));
            beta = beta.min(val);
            if alpha >= beta { break; }
        }
        val
    }
}

fn pick_move(root: &Position, limits: Limits, stop: Arc<AtomicBool>) -> Option<usize> {
    let moves = root.legal_moves();
    if moves.is_empty() { return None; }
    let color = root.turn;
    let deadline = Instant::now() + limits.time.max(Duration::from_millis(10));
    let mut nodes = 0u64;
    let mut best = moves[0];
    let mut best_score = i32::MIN + 1;

    for m in moves {
        if stop.load(AtomicOrdering::Relaxed) || Instant::now() >= deadline { break; }
        let Some(next) = root.apply_move(m) else { continue };
        let s = alpha_beta(
            &next,
            limits.depth.saturating_sub(1),
            i32::MIN + 1,
            i32::MAX - 1,
            color,
            deadline,
            &mut nodes,
            limits.max_nodes,
            &stop,
        );
        if s > best_score {
            best_score = s;
            best = m;
        }
    }
    Some(best)
}

pub struct Thinker {
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<Option<usize>>>,
}

impl Thinker {
    pub fn start<F>(root: &Position, limits: Limits, on_done: F) -> Self
    where
        F: FnOnce() + Send + 'static,
    {
        let root = *root;
        let stop = Arc::new(AtomicBool::new(false));
        let stop_t = stop.clone();
        let handle = thread::spawn(move || {
            let res = pick_move(&root, limits, stop_t);
            on_done();
            res
        });
        Self { stop, handle: Some(handle) }
    }

    pub fn take(&mut self) -> Option<Option<usize>> {
        let h = self.handle.as_ref()?;
        if !h.is_finished() { return None; }
        self.handle.take()?.join().ok()
    }
}

impl Drop for Thinker {
    fn drop(&mut self) {
        self.stop.store(true, AtomicOrdering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fine_partita_i_semi_residui_contano() {
        let mut p = Position { pits: [0; PITS], score_south: 20, score_north: 18, ..Position::default() };
        p.pits[6] = 10; // il Sud non ha semi: i 10 vanno al Nord
        assert_eq!(p.outcome(), Some(Outcome::Win(Color::North)));
    }
}

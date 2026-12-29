use std::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

pub const POINTS: usize = 24;
pub const CHECKERS_PER_SIDE: u8 = 15;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Color {
    White, // muove da 23 verso 0 (casa: 0..6)
    Black, // muove da 0 verso 23 (casa: 18..24)
}

impl Color {
    pub fn opposite(self) -> Self {
        match self {
            Color::White => Color::Black,
            Color::Black => Color::White,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Win(Color),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Step {
    /// `None` = dalla barra; `Some(pt)` = dal punto `0..24`.
    pub from: Option<usize>,
    /// `Some(pt)` = sul punto `0..24`; `None` = fuori dal tavoliere (bearing off).
    pub to: Option<usize>,
    pub die: u8,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Position {
    /// Positivo = Bianco, negativo = Nero (indici 0..23).
    pub points: [i8; POINTS],
    pub bar_white: u8,
    pub bar_black: u8,
    pub off_white: u8,
    pub off_black: u8,
    pub turn: Color,
    /// Dadi residui del turno corrente (max 4 in caso di doppio).
    pub dice: [u8; 4],
    pub dice_len: usize,
    pub rng_state: u64,
}

impl Default for Position {
    fn default() -> Self {
        let mut points = [0i8; POINTS];
        points[0] = -2;
        points[5] = 5;
        points[7] = 3;
        points[11] = -5;
        points[12] = 5;
        points[16] = -3;
        points[18] = -5;
        points[23] = 2;

        let mut pos = Self {
            points,
            bar_white: 0,
            bar_black: 0,
            off_white: 0,
            off_black: 0,
            turn: Color::White,
            dice: [0; 4],
            dice_len: 0,
            rng_state: 0x5EED_CAFE_1234_5678,
        };
        pos.roll_dice();
        pos
    }
}

impl Position {
    /// Posizione iniziale con una sequenza di dadi scelta dal seme.
    pub fn with_seed(seed: u64) -> Self {
        let mut pos = Self { rng_state: seed, ..Self::default() };
        pos.roll_dice();
        pos
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.rng_state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng_state = x;
        x
    }

    pub fn roll_dice(&mut self) {
        let d1 = ((self.next_u64() >> 32) % 6) as u8 + 1;
        let d2 = ((self.next_u64() >> 33) % 6) as u8 + 1;
        if d1 == d2 {
            self.dice = [d1, d1, d1, d1];
            self.dice_len = 4;
        } else {
            self.dice = [d1, d2, 0, 0];
            self.dice_len = 2;
        }
    }

    pub fn active_dice(&self) -> &[u8] {
        &self.dice[..self.dice_len]
    }

    pub fn bar(&self, c: Color) -> u8 {
        if c == Color::White { self.bar_white } else { self.bar_black }
    }

    pub fn off(&self, c: Color) -> u8 {
        if c == Color::White { self.off_white } else { self.off_black }
    }

    pub fn outcome(&self) -> Option<Outcome> {
        if self.off_white >= CHECKERS_PER_SIDE {
            Some(Outcome::Win(Color::White))
        } else if self.off_black >= CHECKERS_PER_SIDE {
            Some(Outcome::Win(Color::Black))
        } else {
            None
        }
    }

    fn all_in_home(&self, c: Color) -> bool {
        if self.bar(c) > 0 {
            return false;
        }
        match c {
            Color::White => (6..POINTS).all(|i| self.points[i] <= 0),
            Color::Black => (0..18).all(|i| self.points[i] >= 0),
        }
    }

    fn is_blocked(&self, pt: usize, c: Color) -> bool {
        let v = self.points[pt];
        if c == Color::White { v <= -2 } else { v >= 2 }
    }

    fn can_bear_off_from(&self, pt: usize, die: u8, c: Color) -> bool {
        if !self.all_in_home(c) {
            return false;
        }
        let d = die as usize;
        match c {
            Color::White => {
                if pt >= 6 {
                    return false;
                }
                if pt + 1 == d {
                    true
                } else if pt + 1 < d {
                    ((pt + 1)..6).all(|i| self.points[i] <= 0)
                } else {
                    false
                }
            }
            Color::Black => {
                if pt < 18 {
                    return false;
                }
                let dist = POINTS - pt; // 1..=6
                if dist == d {
                    true
                } else if dist < d {
                    (18..pt).all(|i| self.points[i] >= 0)
                } else {
                    false
                }
            }
        }
    }

    /// Passi consentiti: si deve usare il maggior numero possibile di dadi e,
    /// se se ne può usare uno solo, il più alto.
    pub fn legal_steps(&self) -> Vec<Step> {
        let steps = self.raw_steps();
        if steps.is_empty() {
            return steps;
        }
        let used: Vec<usize> = steps.iter().map(|&s| 1 + self.apply_raw(s).max_dice_usable()).collect();
        let best = used.iter().copied().max().unwrap_or(0);
        let mut legal: Vec<Step> = steps.into_iter().zip(used).filter(|&(_, n)| n == best).map(|(s, _)| s).collect();
        if best == 1 {
            let high = legal.iter().map(|s| s.die).max().unwrap_or(0);
            legal.retain(|s| s.die == high);
        }
        legal
    }

    fn max_dice_usable(&self) -> usize {
        // portare fuori l'ultima pedina chiude la partita: nessun dado va sprecato
        if self.outcome().is_some() {
            return self.dice_len;
        }
        let mut best = 0;
        for s in self.raw_steps() {
            best = best.max(1 + self.apply_raw(s).max_dice_usable());
            if best == self.dice_len {
                break;
            }
        }
        best
    }

    /// Passi permessi dal tavoliere, un dado alla volta.
    fn raw_steps(&self) -> Vec<Step> {
        if self.outcome().is_some() || self.dice_len == 0 {
            return Vec::new();
        }
        let c = self.turn;
        let mut steps = Vec::new();
        let mut used_dice = [false; 7];

        for &die in self.active_dice() {
            let idx = die as usize;
            if idx == 0 || idx > 6 || used_dice[idx] {
                continue;
            }
            used_dice[idx] = true;

            if self.bar(c) > 0 {
                let target = match c {
                    Color::White => POINTS - idx, // 1 -> 23, 6 -> 18
                    Color::Black => idx - 1,     // 1 -> 0,  6 -> 5
                };
                if !self.is_blocked(target, c) {
                    steps.push(Step { from: None, to: Some(target), die });
                }
                continue;
            }

            for pt in 0..POINTS {
                let owns = if c == Color::White { self.points[pt] > 0 } else { self.points[pt] < 0 };
                if !owns {
                    continue;
                }
                let dest = match c {
                    Color::White => pt.checked_sub(idx),
                    Color::Black => (pt + idx < POINTS).then_some(pt + idx),
                };
                if let Some(to) = dest {
                    if !self.is_blocked(to, c) {
                        steps.push(Step { from: Some(pt), to: Some(to), die });
                    }
                } else if self.can_bear_off_from(pt, die, c) {
                    steps.push(Step { from: Some(pt), to: None, die });
                }
            }
        }
        steps
    }

    pub fn apply_step(&self, step: Step) -> Option<Self> {
        if !self.legal_steps().contains(&step) {
            return None;
        }
        let mut next = self.apply_raw(step);
        if next.outcome().is_none() && next.raw_steps().is_empty() {
            next.turn = self.turn.opposite();
            next.roll_dice();
        }
        Some(next)
    }

    /// Sposta la pedina e consuma il dado, senza cambiare turno. `step` deve venire da `raw_steps`.
    fn apply_raw(&self, step: Step) -> Self {
        let mut next = *self;
        let c = self.turn;
        let sign: i8 = if c == Color::White { 1 } else { -1 };

        let pos_die = next.dice[..next.dice_len].iter().position(|&d| d == step.die).unwrap_or(0);
        for i in pos_die..(next.dice_len - 1) {
            next.dice[i] = next.dice[i + 1];
        }
        next.dice_len -= 1;
        next.dice[next.dice_len] = 0;

        match step.from {
            None => {
                if c == Color::White { next.bar_white -= 1; } else { next.bar_black -= 1; }
            }
            Some(pt) => next.points[pt] -= sign,
        }

        match step.to {
            None => {
                if c == Color::White { next.off_white += 1; } else { next.off_black += 1; }
            }
            Some(to) => {
                let v = next.points[to];
                if c == Color::White && v == -1 {
                    next.points[to] = 0;
                    next.bar_black += 1;
                } else if c == Color::Black && v == 1 {
                    next.points[to] = 0;
                    next.bar_white += 1;
                }
                next.points[to] += sign;
            }
        }

        next
    }

    pub fn pass_turn(&mut self) {
        if self.outcome().is_none() && self.legal_steps().is_empty() {
            self.turn = self.turn.opposite();
            self.roll_dice();
        }
    }

    pub fn evaluate(&self, perspective: Color) -> i32 {
        let sign = if perspective == Color::White { 1 } else { -1 };
        let mut score = (self.off(perspective) as i32 - self.off(perspective.opposite()) as i32) * 100;
        score -= (self.bar(perspective) as i32 - self.bar(perspective.opposite()) as i32) * 35;
        for (pt, &v) in self.points.iter().enumerate() {
            if v == 0 { continue; }
            let dist = if v > 0 { POINTS - 1 - pt } else { pt };
            score += (v as i32) * sign * (dist as i32 / 3 + 1);
        }
        score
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
            history_pos: vec![Position::with_seed(
                std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64),
            )],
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

    pub fn play_step(&mut self, step: Step) -> bool {
        let Some(next) = self.position().apply_step(step) else {
            return false;
        };
        self.history_pos.truncate(self.cursor + 1);
        self.notation.truncate(self.cursor);

        let from_s = step.from.map(|p| (p + 1).to_string()).unwrap_or_else(|| "bar".into());
        let to_s = step.to.map(|p| (p + 1).to_string()).unwrap_or_else(|| "out".into());
        let prefix = if self.position().turn == Color::White { "B" } else { "N" };
        self.notation.push(format!("{prefix} {from_s}->{to_s} ({})", step.die));
        self.history_pos.push(next);
        self.cursor += 1;
        true
    }

    pub fn pass_turn(&mut self) -> bool {
        let cur = *self.position();
        if cur.outcome().is_some() || !cur.legal_steps().is_empty() {
            return false;
        }
        let mut next = cur;
        next.pass_turn();
        if next == cur {
            return false;
        }
        self.history_pos.truncate(self.cursor + 1);
        self.notation.truncate(self.cursor);
        let prefix = if cur.turn == Color::White { "B" } else { "N" };
        self.notation.push(format!("{prefix} passa"));
        self.history_pos.push(next);
        self.cursor += 1;
        true
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub time: Duration,
    pub max_nodes: u64,
    pub noise: i32,
}

fn pick_step(root: &Position, limits: Limits, stop: Arc<AtomicBool>) -> Option<Step> {
    let steps = root.legal_steps();
    if steps.is_empty() {
        return None;
    }
    let color = root.turn;
    let deadline = Instant::now() + limits.time.max(Duration::from_millis(10));
    let mut best = steps[0];
    let mut best_score = i32::MIN;

    for (i, &st) in steps.iter().enumerate() {
        if stop.load(AtomicOrdering::Relaxed) || Instant::now() >= deadline {
            break;
        }
        if limits.max_nodes > 0 && (i as u64) * 32 >= limits.max_nodes {
            break;
        }
        let Some(next) = root.apply_step(st) else { continue };
        let mut s = next.evaluate(color);
        if limits.noise > 0 {
            s += ((i as i32 * 29) % (limits.noise * 2 + 1)) - limits.noise;
        }
        if s > best_score {
            best_score = s;
            best = st;
        }
    }
    Some(best)
}

pub struct Thinker {
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<Option<Step>>>,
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
            let res = pick_step(&root, limits, stop_t);
            on_done();
            res
        });
        Self { stop, handle: Some(handle) }
    }

    pub fn take(&mut self) -> Option<Option<Step>> {
        let h = self.handle.as_ref()?;
        if !h.is_finished() {
            return None;
        }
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

    fn position(points: &[(usize, i8)], dice: [u8; 2]) -> Position {
        let mut p = Position { points: [0; POINTS], ..Position::default() };
        for &(i, v) in points {
            p.points[i] = v;
        }
        p.dice = [dice[0], dice[1], 0, 0];
        p.dice_len = 2;
        p
    }

    #[test]
    fn con_un_solo_dado_utilizzabile_si_usa_il_piu_alto() {
        // una pedina sola: 6 o 2 sono possibili, ma non entrambi (il punto 2 è chiuso)
        let p = position(&[(10, 1), (2, -2)], [6, 2]);
        let legal = p.legal_steps();
        assert!(!legal.is_empty() && legal.iter().all(|s| s.die == 6), "{legal:?}");
    }

    #[test]
    fn si_devono_usare_entrambi_i_dadi_se_possibile() {
        // da 23 il 6 (verso 17) blocca il 5; l'altra pedina permette di usare entrambi
        let p = position(&[(23, 1), (8, 1), (12, -2), (3, -2)], [6, 5]);
        for s in p.legal_steps() {
            let next = p.apply_step(s).unwrap();
            assert_eq!(next.turn, Color::White, "resta il secondo dado dopo {s:?}");
        }
    }
}

//! Go 9×9: regole ad area (cinesi), superko posizionale, cronologia e motore Monte Carlo.
mod ai;
mod rules;
#[cfg(test)]
mod tests;

pub use ai::{choose, Limits, Thinker};
pub use rules::{Color, Game, Move, Position, KOMI, N, SIZE};

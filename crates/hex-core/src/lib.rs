//! Hex 11×11 con regola dello scambio: regole, cronologia e motore Monte Carlo (UCT + RAVE).
mod ai;
mod rules;
#[cfg(test)]
mod tests;

pub use ai::{choose, Limits, Thinker};
pub use rules::{Color, Game, Move, Position, N, SIZE};

//! Gomoku (15×15): 5 in fila, cronologia e IA leggera.
mod ai;
mod rules;

pub use ai::{search, Limits, Thinker};
pub use rules::{Color, Game, Outcome, Position, SIZE, WIN_LEN};

#[cfg(test)]
mod tests;

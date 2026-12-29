//! Tablut (9×9 asimmetrico): cattura per custodia, fuga del re, cronologia e IA leggera.
mod ai;
mod rules;

pub use ai::{search, Limits, Thinker};
pub use rules::{Color, Game, Move, Outcome, Position, N};

#[cfg(test)]
mod tests;

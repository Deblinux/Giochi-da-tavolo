//! Quarto (4×4, 16 pezzi): scelta del pezzo per l'avversario, cronologia e IA leggera.
mod ai;
mod rules;

pub use ai::{search, Limits, Thinker};
pub use rules::{Color, Game, Move, Outcome, Position, PIECES, SIZE, SQUARES};

#[cfg(test)]
mod tests;

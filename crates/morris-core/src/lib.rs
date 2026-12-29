//! Mulino (Nine Men's Morris): regole, cronologia e IA alpha-beta.
mod ai;
mod rules;

pub use ai::{search, Limits, Thinker};
pub use rules::{point_name, Color, Game, Move, Outcome, Position, LINES, POINTS};

#[cfg(test)]
mod tests;

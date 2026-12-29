//! Dama italiana: regole, cronologia e un piccolo motore alpha-beta.
//!
//! Caselle 0 = a1 … 63 = h8. Si gioca sulle case con (colonna + riga) dispari,
//! così ogni giocatore ha una casa scura nell'angolo in basso a destra.
mod ai;
mod rules;

pub use ai::{search, Limits, Thinker};
pub use rules::{square_name, Color, Game, Move, Outcome, Piece, Position};

#[cfg(test)]
mod tests;

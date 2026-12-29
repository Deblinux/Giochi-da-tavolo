//! Motore: ricerca iterativa alpha-beta con quiescenza e tabella di trasposizione.
mod eval;
mod search;
mod uci;

pub use uci::{find_stockfish, UciSettings};
pub use search::{clamp_threads, search, Budget, Level, Limits, SearchResult, Thinker, MATE, MAX_THREADS};

#[cfg(test)]
mod tests;

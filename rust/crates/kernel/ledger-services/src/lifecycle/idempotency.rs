//! A move sent twice with the same key is one move: the second finds the first's outcome.

use crate::lifecycle::transition_result::Outcome;

pub fn replay<'a>(done: &'a [(String, Outcome)], key: &str) -> Option<&'a Outcome> {
    done.iter()
        .find(|(held, _)| held == key)
        .map(|(_, outcome)| outcome)
}

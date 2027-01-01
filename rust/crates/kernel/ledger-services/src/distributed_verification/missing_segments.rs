//! Stretches the authoritative copy has and a copy lacks.

use crate::history::sequence::gaps;

pub fn missing(positions: &[u64], through: u64) -> Vec<(u64, u64)> {
    let mut with_ends = positions.to_vec();
    with_ends.push(0);
    with_ends.push(through + 1);
    gaps(&with_ends)
}

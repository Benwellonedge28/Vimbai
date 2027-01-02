//! A history is continuous only when every position in it is present or was excused by its owner.

use crate::history::sequence::gaps;

pub fn continuous(positions: &[u64], excused: &[u64]) -> bool {
    gaps(positions)
        .iter()
        .all(|(from, to)| (*from..=*to).all(|position| excused.contains(&position)))
}

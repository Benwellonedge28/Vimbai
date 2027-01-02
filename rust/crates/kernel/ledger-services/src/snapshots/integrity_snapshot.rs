//! The checks of one run share one cut; evidence missing at that cut is not filled in from a later read.

pub fn all_at(cuts: &[u64]) -> Option<u64> {
    let first = *cuts.first()?;
    cuts.iter().all(|cut| *cut == first).then_some(first)
}

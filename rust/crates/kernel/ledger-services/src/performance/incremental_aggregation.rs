//! A running total moved on by new entries only, each once, and worked afresh when the entries it follows on from are not the ones
//! it saw.

use std::collections::BTreeSet;

use vimbai_common::Money;

pub struct Running {
    pub total: Money,
    pub applied: BTreeSet<String>,
    pub through: u64,
}

pub fn apply(
    running: &mut Running,
    entry: &str,
    position: u64,
    amount: &Money,
) -> Result<(), &'static str> {
    if position != running.through + 1 {
        return Err("a position was skipped; work the total out again");
    }
    if running.applied.insert(entry.to_owned()) {
        running.total = running.total.plus(amount);
    }
    running.through = position;
    Ok(())
}

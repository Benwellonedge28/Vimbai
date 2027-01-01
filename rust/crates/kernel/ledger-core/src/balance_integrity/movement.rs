//! Movements counted by the entry and line that made them, so an entry read twice is counted once and a correction stays its own
//! movement.

use std::collections::BTreeMap;

use vimbai_common::Money;

use crate::model::entry::Entry;

pub type Counted = BTreeMap<(String, String), (String, Money)>;

/// Adds an entry's lines; lines already counted are left as they are.
pub fn count_once(counted: &mut Counted, entry: &Entry) {
    for one in &entry.lines {
        counted
            .entry((entry.id.to_string(), one.id.to_string()))
            .or_insert_with(|| (one.account.to_string(), one.debit.minus(&one.credit)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn an_entry_read_twice_is_counted_once() {
        let one = entry(
            "b",
            "e1",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        let mut counted = Counted::new();
        count_once(&mut counted, &one);
        count_once(&mut counted, &one);
        assert_eq!(counted.len(), 2);
    }
}

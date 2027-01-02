//! The two views of a history kept apart: what was known at a point in the record, and what is now known about a day. A restatement
//! changes the second and never the first.

use vimbai_common::temporal::CivilDate;

use crate::temporal::bitemporal::effective_history::{view, Fact};

/// The value known about `day` at `known_at`, and the value known about it now.
pub fn two_views<T: Clone>(
    facts: &[Fact<T>],
    day: CivilDate,
    known_at: u64,
    now: u64,
) -> (Option<T>, Option<T>) {
    let latest = |at| {
        view(facts, day, at)
            .into_iter()
            .max_by_key(|fact| fact.recorded)
            .map(|fact| fact.value.clone())
    };
    (latest(known_at), latest(now))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_later_restatement_leaves_what_was_known_then_unchanged() {
        let day = CivilDate::new(2027, 1, 5).unwrap();
        let first = CivilDate::new(2027, 1, 1).unwrap();
        let facts = vec![
            Fact {
                effective: first,
                recorded: 1,
                value: "100",
            },
            Fact {
                effective: first,
                recorded: 10,
                value: "90",
            },
        ];
        assert_eq!(two_views(&facts, day, 5, 20), (Some("100"), Some("90")));
    }
}

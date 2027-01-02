//! The same inputs give the same answer: the same refusal codes in the same order and the same exact totals, however the inputs were
//! laid out in memory or which thread ran them.

use vimbai_common::Money;

use crate::invariants::evaluation::evaluate;
use crate::model::entry::Entry;

#[derive(Debug, PartialEq, Eq)]
pub struct Answer {
    pub codes: Vec<&'static str>,
    pub debits: Money,
    pub credits: Money,
}

pub fn answer(entry: &Entry) -> Answer {
    Answer {
        codes: evaluate(entry).iter().map(|one| one.error.code()).collect(),
        debits: Money::sum(entry.lines.iter().map(|one| &one.debit)),
        credits: Money::sum(entry.lines.iter().map(|one| &one.credit)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn the_same_entry_gives_the_same_answer_every_time() {
        let odd = entry(
            "b",
            "e",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "4")],
        );
        let first = answer(&odd);
        for _ in 0..10 {
            assert_eq!(answer(&odd.clone()), first);
        }
        assert!(!first.codes.is_empty());
    }
}

//! The figures of a committed entry as they were committed. A later correction is shown beside it as its own entry; the original's
//! figures never change to show the corrected amount.

use vimbai_common::Money;

use crate::model::entry::Entry;

#[derive(Debug, PartialEq, Eq)]
pub struct PayloadView {
    pub entry: String,
    pub debits: Money,
    pub corrections: Vec<(String, Money)>,
}

fn debits(entry: &Entry) -> Money {
    Money::sum(entry.lines.iter().map(|one| &one.debit))
}

pub fn view_with_corrections(original: &Entry, corrections: &[&Entry]) -> PayloadView {
    PayloadView {
        entry: original.id.to_string(),
        debits: debits(original),
        corrections: corrections
            .iter()
            .map(|one| (one.id.to_string(), debits(one)))
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn the_original_shows_ten_and_the_correction_shows_two_beside_it() {
        let j1 = entry(
            "b",
            "J1",
            vec![line("1", "cash", "10", "0"), line("2", "sales", "0", "10")],
        );
        let c1 = entry(
            "b",
            "C1",
            vec![line("1", "sales", "2", "0"), line("2", "cash", "0", "2")],
        );
        let view = view_with_corrections(&j1, &[&c1]);
        assert_eq!(view.debits, Money::parse("10").unwrap());
        assert_eq!(
            view.corrections,
            vec![("C1".to_owned(), Money::parse("2").unwrap())]
        );
    }
}

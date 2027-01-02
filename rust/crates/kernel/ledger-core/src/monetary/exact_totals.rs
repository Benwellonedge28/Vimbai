//! Totals over a complete group of amounts, exactly, with no rounding. A group known to be incomplete gives no total rather than a
//! partial one passed off as whole.

use vimbai_common::Money;

use crate::diagnostics::redaction::Field;

pub fn exact_total(amounts: &[Money], complete: bool) -> Option<Money> {
    complete.then(|| Money::sum(amounts))
}

/// As shown to a reader: an incomplete group is withheld, never shown as the part that was seen.
pub fn shown_total(amounts: &[Money], complete: bool) -> Field {
    match exact_total(amounts, complete) {
        Some(total) => Field::Shown(total.to_fixed(6)),
        None => Field::Withheld,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_total_keeps_every_place_and_an_incomplete_group_has_none() {
        let amounts = [
            Money::parse("0.000001").unwrap(),
            Money::parse("0.000002").unwrap(),
        ];
        assert_eq!(
            exact_total(&amounts, true),
            Some(Money::parse("0.000003").unwrap())
        );
        assert_eq!(exact_total(&amounts, false), None);
        assert_eq!(shown_total(&amounts, false), Field::Withheld);
    }
}

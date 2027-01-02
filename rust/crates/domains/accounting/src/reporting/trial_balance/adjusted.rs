//! The adjusted trial balance: posted adjustments up to the cutoff are added, and the unadjusted figures stay alongside
//! for comparison.

use super::unadjusted::unadjusted;
use super::{build, Entry, TrialBalance, Variant};

pub fn adjusted(
    book: &str,
    cutoff: &str,
    entries: &[Entry],
    required: &[&str],
) -> (TrialBalance, TrialBalance) {
    let before = unadjusted(book, cutoff, entries, &[]);
    let after = build(
        Variant::Adjusted,
        book,
        cutoff,
        entries,
        |entry| !entry.closing,
        required,
    );
    (before, after)
}

#[cfg(test)]
mod tests {
    use super::super::entry;
    use super::*;
    use vimbai_common::Money;

    #[test]
    fn the_unadjusted_figures_stay_for_comparison() {
        let mut adjustment = entry("adj-1", "expense", "accrual", "5");
        adjustment.adjustment = true;
        let (before, after) = adjusted(
            "book-b",
            "2027-01-31",
            &[entry("je-1", "expense", "cash", "10"), adjustment],
            &["je-1", "adj-1"],
        );
        let expense = ("expense".to_string(), "USD".to_string());
        assert_eq!(before.balances[&expense], Money::parse("10").unwrap());
        assert_eq!(after.balances[&expense], Money::parse("15").unwrap());
        assert!(after.complete);
    }
}

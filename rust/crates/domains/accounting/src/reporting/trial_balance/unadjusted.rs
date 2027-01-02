//! The unadjusted trial balance: built from postings before adjustments, at the cut, stating its scope, currency and the
//! lines it covers even when it balances.

use super::{build, Entry, TrialBalance, Variant};

pub fn unadjusted(book: &str, cutoff: &str, entries: &[Entry], required: &[&str]) -> TrialBalance {
    build(
        Variant::Unadjusted,
        book,
        cutoff,
        entries,
        |entry| !entry.adjustment && !entry.closing,
        required,
    )
}

#[cfg(test)]
mod tests {
    use super::super::entry;
    use super::*;

    #[test]
    fn adjustments_are_left_out() {
        let mut adjustment = entry("adj-1", "expense", "accrual", "5");
        adjustment.adjustment = true;
        let balance = unadjusted(
            "book-b",
            "2027-01-31",
            &[entry("je-1", "cash", "revenue", "100"), adjustment],
            &["je-1"],
        );
        assert_eq!(balance.entries, vec!["je-1".to_string()]);
        assert!(balance.complete);
    }
}

//! Tax reconciliation: assessed tax, the recognised balance, the accepted filing and the applied settlement are compared
//! separately. Expected and observed obligations are matched by reference, not by total: A and B expected against A and C
//! observed shows B missing and C unexpected, even though both total 10.

use std::collections::BTreeSet;

pub fn compare<'a>(expected: &[&'a str], observed: &[&'a str]) -> (Vec<&'a str>, Vec<&'a str>) {
    let expected: BTreeSet<&str> = expected.iter().copied().collect();
    let observed: BTreeSet<&str> = observed.iter().copied().collect();
    (
        expected.difference(&observed).copied().collect(),
        observed.difference(&expected).copied().collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_totals_do_not_hide_a_mismatch() {
        assert_eq!(compare(&["A", "B"], &["A", "C"]), (vec!["B"], vec!["C"]));
    }
}

//! Reconciling receivables: the subledger's and the control account's identities are matched at compatible cuts. Equal
//! totals do not prove that every item is mapped.

use std::collections::BTreeSet;

pub fn unmapped<'a>(subledger: &[&'a str], control: &[&'a str]) -> (Vec<&'a str>, Vec<&'a str>) {
    let left: BTreeSet<&str> = subledger.iter().copied().collect();
    let right: BTreeSet<&str> = control.iter().copied().collect();
    (
        left.difference(&right).copied().collect(),
        right.difference(&left).copied().collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identities_not_totals() {
        assert_eq!(
            unmapped(&["inv-1", "inv-2"], &["inv-1", "inv-3"]),
            (vec!["inv-2"], vec!["inv-3"])
        );
    }
}

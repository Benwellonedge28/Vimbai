//! Reconciling a migration: old and candidate balances are compared, and every source row is joined to its target
//! independently. Sets that both total USD 20 but differ in one source id show a lineage difference; a missing legacy id
//! and a changed amount are two separate findings.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub enum Finding {
    Missing(String),
    AmountChanged(String),
    Orphan(String),
}

pub fn findings(old: &[(&str, Money)], candidate: &[(&str, Money)]) -> Vec<Finding> {
    let mut found = Vec::new();
    for (id, amount) in old {
        match candidate.iter().find(|(held, _)| held == id) {
            None => found.push(Finding::Missing((*id).into())),
            Some((_, held)) if held != amount => found.push(Finding::AmountChanged((*id).into())),
            Some(_) => {}
        }
    }
    found.extend(
        candidate
            .iter()
            .filter(|(id, _)| !old.iter().any(|(held, _)| held == id))
            .map(|(id, _)| Finding::Orphan((*id).into())),
    );
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matching_totals_can_hide_lineage_differences() {
        let money = |text: &str| Money::parse(text).unwrap();
        let old = [("A", money("10")), ("B", money("10"))];
        let candidate = [("A", money("10")), ("C", money("10"))];
        assert_eq!(
            findings(&old, &candidate),
            vec![Finding::Missing("B".into()), Finding::Orphan("C".into())]
        );
        assert_eq!(
            findings(&old, &[("A", money("12"))]),
            vec![
                Finding::AmountChanged("A".into()),
                Finding::Missing("B".into())
            ]
        );
    }
}

//! An adjustment is a new entry in the original's Book that names it, and it needs every rule that applies to it. A rule that was not
//! checked leaves the adjustment incomplete, not passed.

use crate::corrections::adjustment::linkage::AdjustmentLink;
use crate::foundation::errors::LedgerError;
use crate::model::entry::Entry;

#[derive(Debug, PartialEq, Eq)]
pub enum AdjustmentCheck {
    Passed,
    Incomplete { unchecked: Vec<&'static str> },
}

pub fn check_adjustment(
    adjustment: &Entry,
    link: &AdjustmentLink,
    original: &Entry,
    checked: &[&'static str],
    required: &[&'static str],
) -> Result<AdjustmentCheck, LedgerError> {
    original.scope.require(&adjustment.scope)?;
    if adjustment.id == link.original || original.id != link.original {
        return Err(LedgerError::UnknownOriginal {
            entry: link.original.to_string(),
        });
    }
    let unchecked: Vec<&'static str> = required
        .iter()
        .filter(|one| !checked.contains(one))
        .copied()
        .collect();
    Ok(if unchecked.is_empty() {
        AdjustmentCheck::Passed
    } else {
        AdjustmentCheck::Incomplete { unchecked }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn an_adjustment_is_a_new_entry_in_the_same_book_and_unchecked_rules_leave_it_incomplete() {
        let original = entry(
            "b",
            "e1",
            vec![line("1", "cash", "10", "0"), line("2", "sales", "0", "10")],
        );
        let fix = entry(
            "b",
            "e2",
            vec![line("1", "sales", "2", "0"), line("2", "cash", "0", "2")],
        );
        let link = AdjustmentLink {
            original: original.id.clone(),
            revision: 1,
        };
        assert_eq!(
            check_adjustment(&fix, &link, &original, &["period"], &["period", "policy"]),
            Ok(AdjustmentCheck::Incomplete {
                unchecked: vec!["policy"]
            })
        );
        assert_eq!(
            check_adjustment(&fix, &link, &original, &["period"], &["period"]),
            Ok(AdjustmentCheck::Passed)
        );
        let elsewhere = entry("c", "e2", fix.lines.clone());
        assert!(check_adjustment(&elsewhere, &link, &original, &[], &[]).is_err());
    }
}

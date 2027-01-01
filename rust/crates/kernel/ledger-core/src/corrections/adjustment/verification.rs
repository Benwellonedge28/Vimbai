//! Checking an adjustment after the fact: it is linked to its original, it balances, and a store confirmed it. A balanced adjustment with
//! no receipt is not a committed one.

use crate::corrections::adjustment::linkage::AdjustmentLink;
use crate::foundation::errors::LedgerError;
use crate::invariants::double_entry::check_double_entry;
use crate::model::entry::Entry;

#[derive(Debug, PartialEq, Eq)]
pub enum AdjustmentStanding {
    Committed,
    BalancedNotCommitted,
}

pub fn verify_adjustment(
    adjustment: &Entry,
    link: &AdjustmentLink,
    original: &Entry,
    receipt: Option<&str>,
) -> Result<AdjustmentStanding, LedgerError> {
    if original.id != link.original {
        return Err(LedgerError::UnknownOriginal {
            entry: link.original.to_string(),
        });
    }
    original.scope.require(&adjustment.scope)?;
    check_double_entry(adjustment)?;
    Ok(if receipt.is_some() {
        AdjustmentStanding::Committed
    } else {
        AdjustmentStanding::BalancedNotCommitted
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn a_balanced_adjustment_without_a_receipt_is_not_committed() {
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
            verify_adjustment(&fix, &link, &original, None),
            Ok(AdjustmentStanding::BalancedNotCommitted)
        );
        assert_eq!(
            verify_adjustment(&fix, &link, &original, Some("r-9")),
            Ok(AdjustmentStanding::Committed)
        );
    }
}

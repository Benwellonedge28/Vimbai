//! Checking a restatement: the old figure it names is the one that was reported, the chain of restatements holds, and the new figure is
//! called committed only with a receipt.

use crate::corrections::restatement::correction_chain::check_chain;
use crate::corrections::restatement::historical_binding::{Reported, Restated};
use crate::foundation::errors::LedgerError;

#[derive(Debug, PartialEq, Eq)]
pub enum RestatementStanding {
    Committed,
    Proposed,
}

pub fn verify_restatement(
    restated: &Restated,
    as_reported: &Reported,
    original: &str,
    chain: &[(String, String)],
    receipt: Option<&str>,
) -> Result<RestatementStanding, LedgerError> {
    if restated.previously != *as_reported || restated.known_at <= as_reported.known_at {
        return Err(LedgerError::CoverageMismatch);
    }
    check_chain(original, chain)?;
    Ok(if receipt.is_some() {
        RestatementStanding::Committed
    } else {
        RestatementStanding::Proposed
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_common::temporal::CivilDate;
    use vimbai_common::Money;

    #[test]
    fn a_restatement_of_another_figure_is_refused_and_one_without_a_receipt_is_only_proposed() {
        let m = |text: &str| Money::parse(text).unwrap();
        let old = Reported {
            value: m("100"),
            for_day: CivilDate::new(2026, 12, 31).unwrap(),
            known_at: 40,
        };
        let new = Restated {
            previously: old.clone(),
            now: m("90"),
            known_at: 55,
        };
        let chain = [("R1".to_owned(), "R0".to_owned())];
        assert_eq!(
            verify_restatement(&new, &old, "R0", &chain, None),
            Ok(RestatementStanding::Proposed)
        );
        assert_eq!(
            verify_restatement(&new, &old, "R0", &chain, Some("r")),
            Ok(RestatementStanding::Committed)
        );
        let other = Reported {
            value: m("101"),
            ..old
        };
        assert!(verify_restatement(&new, &other, "R0", &chain, None).is_err());
    }
}

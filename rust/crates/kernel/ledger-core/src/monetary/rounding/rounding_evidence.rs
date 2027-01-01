//! What a rounding left behind: the exact value, the rounded value, the policy used and the residual, each kept. This module records a
//! rounding; it does not do one.

use vimbai_common::Money;

use crate::foundation::errors::LedgerError;
use crate::monetary::rounding::policy_reference::RoundingPolicyRef;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoundingEvidence {
    pub exact: Money,
    pub rounded: Money,
    pub residual: Money,
    pub policy: RoundingPolicyRef,
}

impl RoundingEvidence {
    /// The record, if its parts agree: rounded plus residual is the exact value.
    pub fn new(
        exact: Money,
        rounded: Money,
        residual: Money,
        policy: RoundingPolicyRef,
    ) -> Result<Self, LedgerError> {
        if rounded.plus(&residual) != exact {
            return Err(LedgerError::CoverageMismatch);
        }
        Ok(Self {
            exact,
            rounded,
            residual,
            policy,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::currency::rounding_constraints::{Mode, RoundingPolicy};

    #[test]
    fn a_rounding_record_whose_parts_do_not_add_back_is_refused() {
        let policy = RoundingPolicyRef {
            name: "cash".into(),
            edition: 1,
            scope: "b".into(),
            rule: RoundingPolicy {
                places: 2,
                mode: Mode::HalfUp,
            },
        };
        let m = |text: &str| Money::parse(text).unwrap();
        assert!(
            RoundingEvidence::new(m("10.125"), m("10.13"), m("-0.005"), policy.clone()).is_ok()
        );
        assert!(RoundingEvidence::new(m("10.125"), m("10.13"), m("0"), policy).is_err());
    }
}

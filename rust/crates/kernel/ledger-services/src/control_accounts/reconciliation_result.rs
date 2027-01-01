//! The outcome of a reconciliation: the variance, how much of each side was seen and the breaks still open. A zero variance with a
//! break open, or with either side partly seen, is not reconciled.

use crate::control_accounts::reconciliation_policy::ReconciliationPolicy;
use crate::control_accounts::variance::Variance;
use crate::foundation::completeness::Completeness;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Standing {
    Reconciled,
    WithinTolerance,
    Unreconciled,
    /// One side was not fully read, so nothing is claimed.
    NotJudged,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReconciliationResult {
    pub variance: Variance,
    pub control_coverage: Completeness,
    pub member_coverage: Completeness,
    pub open_breaks: usize,
    pub standing: Standing,
}

impl ReconciliationResult {
    pub fn judge(
        variance: Variance,
        control_coverage: Completeness,
        member_coverage: Completeness,
        open_breaks: usize,
        policy: &ReconciliationPolicy,
    ) -> Self {
        let standing = if control_coverage != Completeness::Complete
            || member_coverage != Completeness::Complete
        {
            Standing::NotJudged
        } else if open_breaks > 0 || !policy.within(&variance) {
            Standing::Unreconciled
        } else if variance.signed.is_zero() {
            Standing::Reconciled
        } else {
            Standing::WithinTolerance
        };
        Self {
            variance,
            control_coverage,
            member_coverage,
            open_breaks,
            standing,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_common::Money;

    #[test]
    fn a_zero_variance_with_a_break_open_is_not_reconciled() {
        let zero = Variance::between("USD", &Money::zero(), &Money::zero());
        let policy = ReconciliationPolicy::shipped();
        let judged = |breaks, members| {
            ReconciliationResult::judge(
                zero.clone(),
                Completeness::Complete,
                members,
                breaks,
                &policy,
            )
            .standing
        };
        assert_eq!(judged(0, Completeness::Complete), Standing::Reconciled);
        assert_eq!(judged(1, Completeness::Complete), Standing::Unreconciled);
        assert_eq!(judged(0, Completeness::Partial), Standing::NotJudged);
    }
}

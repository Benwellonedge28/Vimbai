//! Compute changes only after both evaluations returned a determinate outcome.

use crate::evaluation::{DecisionOutcome, Obligation, Verdict};

pub(super) struct Change<'a> {
    before: &'a DecisionOutcome,
    after: &'a DecisionOutcome,
}

impl<'a> Change<'a> {
    pub(super) fn new(before: &'a DecisionOutcome, after: &'a DecisionOutcome) -> Option<Self> {
        (before.verdict != Verdict::Indeterminate && after.verdict != Verdict::Indeterminate)
            .then_some(Self { before, after })
    }

    pub(super) fn newly_permitted(&self) -> bool {
        self.before.verdict != Verdict::Permit && self.after.verdict == Verdict::Permit
    }

    pub(super) fn removed(&self, obligation: Obligation) -> bool {
        self.after.verdict == Verdict::Permit
            && self.before.obligations.contains(&obligation)
            && !self.after.obligations.contains(&obligation)
    }

    pub(super) fn removed_step_up(&self) -> bool {
        self.before.verdict == Verdict::StepUpRequired
            && matches!(
                self.after.verdict,
                Verdict::Permit | Verdict::ApprovalRequired
            )
    }

    pub(super) fn removed_approval(&self) -> bool {
        self.after.verdict == Verdict::Permit
            && (self.before.verdict == Verdict::ApprovalRequired
                || self.removed(Obligation::Approval))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn outcome(verdict: Verdict, obligations: &[Obligation]) -> DecisionOutcome {
        DecisionOutcome {
            verdict,
            reason: None,
            obligations: obligations.to_vec(),
        }
    }

    #[test]
    fn losing_step_up_and_approval_are_distinct() {
        let step_up = outcome(Verdict::StepUpRequired, &[Obligation::Approval]);
        let approval = outcome(Verdict::ApprovalRequired, &[Obligation::Approval]);
        let permit = outcome(Verdict::Permit, &[]);
        let weaker = Change::new(&step_up, &approval).unwrap();
        assert!(weaker.removed_step_up());
        assert!(!weaker.removed_approval());
        assert!(!weaker.newly_permitted());
        let weaker = Change::new(&approval, &permit).unwrap();
        assert!(!weaker.removed_step_up());
        assert!(weaker.removed_approval());
        assert!(weaker.newly_permitted());
    }

    #[test]
    fn indeterminate_outcomes_do_not_support_retrospective_grant_claims() {
        let unknown = outcome(Verdict::Indeterminate, &[]);
        let permit = outcome(Verdict::Permit, &[]);
        assert!(Change::new(&permit, &unknown).is_none());
        assert!(Change::new(&unknown, &permit).is_none());
    }
}

//! Combine outcomes without allowing a narrower rule to override a refusal.

use crate::evaluation::{DecisionReason, Verdict};

use super::{book, RuleLayer};

#[derive(Default)]
pub(crate) struct Restrictions {
    matched_book: bool,
    denied: bool,
    indeterminate: bool,
    step_up: bool,
}

impl Restrictions {
    pub(crate) fn matched(&mut self, layer: RuleLayer) {
        self.matched_book |= book::supplies_book_policy(layer);
    }

    pub(crate) fn deny_if(&mut self, denied: bool) {
        self.denied |= denied;
    }

    pub(crate) fn needs_step_up_if(&mut self, step_up: bool) {
        self.step_up |= step_up;
    }

    pub(crate) fn invalid(&mut self) {
        self.indeterminate = true;
    }

    pub(crate) fn resolve(self) -> Result<bool, (Verdict, DecisionReason)> {
        if self.denied {
            Err((Verdict::Deny, DecisionReason::BookRestriction))
        } else if self.indeterminate {
            Err((Verdict::Indeterminate, DecisionReason::InvalidEvidence))
        } else if !self.matched_book {
            Err((Verdict::Deny, DecisionReason::BookPolicyMissing))
        } else {
            Ok(self.step_up)
        }
    }
}

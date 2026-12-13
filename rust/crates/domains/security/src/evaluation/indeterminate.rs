//! Unusable attributes and invalid policy comparisons must stop enforcement.

use vimbai_abac::RuleOutcome;

pub(super) fn invalid_comparison(outcome: &RuleOutcome) -> bool {
    !matches!(
        outcome.reason,
        "matched" | "no_match" | "action_scope" | "disabled"
    )
}

//! Materiality controls: evidence-backed thresholds decide treatment and disclosure. They never loosen the rule that a
//! posting conserves exactly.

use vimbai_common::Money;

pub fn needs_review(amount: &Money, threshold: &Money, evidence_for_threshold: bool) -> bool {
    !evidence_for_threshold || !amount.abs().minus(threshold).is_negative()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unsupported_threshold_reviews_everything() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert!(needs_review(&money("1"), &money("100"), false));
        assert!(!needs_review(&money("1"), &money("100"), true));
        assert!(needs_review(&money("-150"), &money("100"), true));
    }
}

//! Probability gates: where the policy uses one, the evidence at this cut is compared with the gate. An unavailable
//! estimate, a measured probability of zero and a failed threshold are three different answers.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub enum Gate {
    NotApplicable,
    Passed,
    BelowThreshold,
    Unavailable,
}

pub fn gate(policy_threshold: Option<&Money>, estimate: Option<&Money>) -> Gate {
    let Some(threshold) = policy_threshold else {
        return Gate::NotApplicable;
    };
    match estimate {
        None => Gate::Unavailable,
        Some(probability) if probability.minus(threshold).is_negative() => Gate::BelowThreshold,
        Some(_) => Gate::Passed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unavailable_zero_and_failure_differ() {
        let threshold = Money::parse("0.5").unwrap();
        assert_eq!(gate(Some(&threshold), None), Gate::Unavailable);
        assert_eq!(
            gate(Some(&threshold), Some(&Money::zero())),
            Gate::BelowThreshold
        );
        assert_eq!(
            gate(Some(&threshold), Some(&Money::parse("0.7").unwrap())),
            Gate::Passed
        );
        assert_eq!(gate(None, None), Gate::NotApplicable);
    }
}

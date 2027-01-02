//! Tolerances: an approved, explicit threshold in the right unit classifies a difference as within tolerance. The amount
//! stays exactly as it is, and the exception is not erased.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub struct Classified {
    pub difference: Money,
    pub within_tolerance: bool,
}

pub fn classify(difference: &Money, threshold: Option<&Money>) -> Classified {
    let within = threshold.is_some_and(|limit| !limit.minus(&difference.abs()).is_negative());
    Classified {
        difference: difference.clone(),
        within_tolerance: within,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_cents_under_ten_is_within_but_still_five_cents() {
        let result = classify(
            &Money::parse("0.05").unwrap(),
            Some(&Money::parse("0.10").unwrap()),
        );
        assert!(result.within_tolerance);
        assert_eq!(result.difference, Money::parse("0.05").unwrap());
        assert!(!classify(&Money::parse("0.05").unwrap(), None).within_tolerance);
    }
}

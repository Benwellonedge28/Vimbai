//! Checking completeness: the segments present are all those named.

use std::collections::BTreeSet;

use super::Check;
use crate::container::integrity::completeness;

pub fn check(named: &BTreeSet<String>, present: &BTreeSet<String>) -> Check {
    let missing = completeness::missing(named, present);
    if completeness::complete(named, present) {
        Check {
            name: "completeness",
            passed: true,
            detail: String::new(),
        }
    } else {
        Check {
            name: "completeness",
            passed: false,
            detail: format!("Missing: {}.", missing.join(", ")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_segment_is_named() {
        let named: BTreeSet<String> = ["a".into(), "b".into()].into();
        let result = check(&named, &["a".to_string()].into());
        assert!(!result.passed);
        assert_eq!(result.detail, "Missing: b.");
    }
}

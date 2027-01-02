//! The grade is earned when every mandatory check passed; optional passes add nothing to it.

use std::collections::BTreeMap;

use crate::foundation::results::Grade;
use crate::verification::result::Outcome;

pub fn grade(outcomes: &BTreeMap<String, Outcome>, mandatory: &[String], asked: Grade) -> Grade {
    let all_passed = mandatory
        .iter()
        .all(|check| outcomes.get(check) == Some(&Outcome::Pass));
    if all_passed {
        asked
    } else if outcomes.values().any(|outcome| *outcome == Outcome::Pass) {
        Grade::Partial
    } else {
        Grade::Unknown
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn optional_passes_do_not_make_up_for_a_mandatory_failure() {
        let outcomes: BTreeMap<String, Outcome> = [
            ("balance".to_owned(), Outcome::Fail("off by 1".into())),
            ("names".to_owned(), Outcome::Pass),
        ]
        .into();
        assert_eq!(
            grade(&outcomes, &["balance".into()], Grade::Verified),
            Grade::Partial
        );
        let passed: BTreeMap<String, Outcome> = [("balance".to_owned(), Outcome::Pass)].into();
        assert_eq!(
            grade(&passed, &["balance".into()], Grade::Verified),
            Grade::Verified
        );
    }
}

//! Conditions that must all hold before a value is used.

use super::types::Name;
use crate::errors::ValidationError;

/// What a check found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Finding {
    Holds,
    Fails,
    /// The check could not be made.
    Unavailable,
}

/// The conditions a value needs, and what was found for each. A condition nobody has checked yet counts as unavailable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvariantEvidence(Vec<(Name, Finding)>);

impl InvariantEvidence {
    /// Name every condition that is needed, before any is checked. None at all would pass anything, so that is refused.
    pub fn requiring(conditions: impl IntoIterator<Item = Name>) -> Result<Self, ValidationError> {
        let mut required: Vec<(Name, Finding)> = Vec::new();
        for name in conditions {
            if required.iter().any(|(known, _)| *known == name) {
                return Err(ValidationError::Conflict);
            }
            required.push((name, Finding::Unavailable));
        }
        if required.is_empty() {
            return Err(ValidationError::Missing);
        }
        Ok(InvariantEvidence(required))
    }

    /// Write down what a check found. A failure stays: a later check cannot turn it into a pass.
    pub fn record(&mut self, condition: &Name, finding: Finding) -> Result<(), ValidationError> {
        let (_, found) = self
            .0
            .iter_mut()
            .find(|(name, _)| name == condition)
            .ok_or(ValidationError::Conflict)?;
        if *found != Finding::Fails {
            *found = finding;
        }
        Ok(())
    }

    /// The conditions that do not hold or could not be checked, in the order they were required.
    pub fn unmet(&self) -> impl Iterator<Item = (&Name, Finding)> {
        self.0
            .iter()
            .filter(|(_, finding)| *finding != Finding::Holds)
            .map(|(name, finding)| (name, *finding))
    }
}

/// Pass only when every condition holds. A condition that fails is reported before one that could not be checked.
pub fn check_invariant(evidence: &InvariantEvidence) -> Result<(), ValidationError> {
    let mut unmet = evidence.unmet().map(|(_, finding)| finding).peekable();
    if unmet.peek().is_none() {
        Ok(())
    } else if unmet.any(|finding| finding == Finding::Fails) {
        Err(ValidationError::Failed)
    } else {
        Err(ValidationError::Unverified)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(text: &str) -> Name {
        Name::new(text).expect("a name")
    }

    fn two() -> InvariantEvidence {
        InvariantEvidence::requiring([name("balanced"), name("same_currency")]).expect("two")
    }

    #[test]
    fn one_condition_that_fails_or_was_not_checked_is_enough_to_refuse() {
        let mut evidence = two();
        assert_eq!(check_invariant(&evidence), Err(ValidationError::Unverified));
        evidence
            .record(&name("balanced"), Finding::Holds)
            .expect("known");
        assert_eq!(check_invariant(&evidence), Err(ValidationError::Unverified));
        let mut failing = evidence.clone();
        failing
            .record(&name("same_currency"), Finding::Fails)
            .expect("known");
        assert_eq!(check_invariant(&failing), Err(ValidationError::Failed));
        evidence
            .record(&name("same_currency"), Finding::Holds)
            .expect("known");
        assert_eq!(check_invariant(&evidence), Ok(()));
    }

    #[test]
    fn a_failure_is_reported_even_when_another_condition_is_unchecked() {
        let mut evidence = two();
        evidence
            .record(&name("same_currency"), Finding::Fails)
            .expect("known");
        assert_eq!(check_invariant(&evidence), Err(ValidationError::Failed));
        let unmet: Vec<_> = evidence.unmet().map(|(name, _)| name.as_str()).collect();
        assert_eq!(unmet, ["balanced", "same_currency"]);
    }

    #[test]
    fn a_failure_cannot_be_recorded_away() {
        let mut evidence = InvariantEvidence::requiring([name("balanced")]).expect("one");
        for finding in [Finding::Fails, Finding::Holds] {
            evidence.record(&name("balanced"), finding).expect("known");
        }
        assert_eq!(check_invariant(&evidence), Err(ValidationError::Failed));
    }

    #[test]
    fn requiring_nothing_or_the_same_thing_twice_is_refused() {
        assert_eq!(
            InvariantEvidence::requiring([]),
            Err(ValidationError::Missing)
        );
        assert_eq!(
            InvariantEvidence::requiring([name("a"), name("a")]),
            Err(ValidationError::Conflict)
        );
        assert_eq!(
            two().record(&name("something_else"), Finding::Holds),
            Err(ValidationError::Conflict)
        );
    }
}

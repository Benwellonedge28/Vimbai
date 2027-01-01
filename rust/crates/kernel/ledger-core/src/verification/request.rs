//! A request to verify: which Book, up to which entry, which checks, and what grade of assurance is wanted. A request for the whole
//! history must name where the history ends; one check passing never answers a request for the whole.

use crate::foundation::errors::LedgerError;
use crate::foundation::scope::LedgerScope;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Grade {
    OneCheck,
    WholeHistory,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifyRequest {
    pub scope: LedgerScope,
    pub through: Option<u64>,
    pub checks: Vec<String>,
    pub grade: Grade,
}

impl VerifyRequest {
    pub fn check(&self) -> Result<(), LedgerError> {
        if self.checks.is_empty() {
            return Err(LedgerError::Unreadable {
                what: "the checks to run",
                said: String::new(),
            });
        }
        if self.grade == Grade::WholeHistory && self.through.is_none() {
            return Err(LedgerError::Unreadable {
                what: "where the history to verify ends",
                said: String::new(),
            });
        }
        Ok(())
    }

    /// Whether what was run answers this request.
    pub fn answered_by(&self, grade_reached: Grade) -> bool {
        grade_reached >= self.grade
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::scope;

    #[test]
    fn a_whole_history_request_needs_its_end_and_one_passed_check_does_not_answer_it() {
        let mut ask = VerifyRequest {
            scope: scope("b"),
            through: None,
            checks: vec!["chain".into()],
            grade: Grade::WholeHistory,
        };
        assert!(ask.check().is_err());
        ask.through = Some(40);
        assert!(ask.check().is_ok());
        assert!(!ask.answered_by(Grade::OneCheck));
        assert!(ask.answered_by(Grade::WholeHistory));
    }
}

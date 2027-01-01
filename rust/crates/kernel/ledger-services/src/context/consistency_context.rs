//! The grade a request asks for, kept apart from the grade it was given. Asking for a snapshot does not make a read one.

use crate::foundation::Grade;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConsistencyContext {
    pub requested: Grade,
    pub actual: Grade,
}

impl ConsistencyContext {
    pub fn requested(grade: Grade) -> Self {
        Self {
            requested: grade,
            actual: Grade::Unknown,
        }
    }

    pub fn observed(mut self, grade: Option<Grade>) -> Self {
        self.actual = grade.unwrap_or(Grade::Unknown);
        self
    }

    pub fn met(&self) -> bool {
        self.actual >= self.requested
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_requested_snapshot_with_no_observation_is_unknown_and_not_met() {
        let context = ConsistencyContext::requested(Grade::Complete).observed(None);
        assert_eq!(context.requested, Grade::Complete);
        assert_eq!(context.actual, Grade::Unknown);
        assert!(!context.met());
    }
}

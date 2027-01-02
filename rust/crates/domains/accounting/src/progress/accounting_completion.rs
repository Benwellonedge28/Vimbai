//! Accounting completion as progress: obligations completed with evidence, against the stated coverage and cutoff, not the
//! number of jobs run. Three obligations with one receipt, one draft and one missing are one of three complete.

pub use crate::queries::accounting_completion::{complete, Stage};

pub fn completed_of(obligations: &[Stage]) -> (usize, usize) {
    (
        obligations
            .iter()
            .filter(|stage| **stage == Stage::Done)
            .count(),
        obligations.len(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_of_three_is_complete() {
        assert_eq!(
            completed_of(&[Stage::Done, Stage::Pending, Stage::Missing]),
            (1, 3)
        );
    }
}

//! Impairment: assessment, a measured loss and any permitted reversal are distinct, approved steps. An assessment is not a
//! posted loss.

pub mod indicators;
pub mod recognition;
pub mod recoverable_amount;
pub mod reversal;

#[derive(Debug, PartialEq, Eq)]
pub enum Step {
    Assessed,
    LossRecognised,
    Reversed,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_assessment_is_not_a_loss() {
        assert_ne!(Step::Assessed, Step::LossRecognised);
    }
}

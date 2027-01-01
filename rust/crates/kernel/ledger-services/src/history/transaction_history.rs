//! A transaction's attempts and its effect, related but apart: an attempt that timed out is not a second transaction.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attempt {
    pub at: String,
    pub outcome: String,
}

pub fn effects(attempts: &[Attempt]) -> usize {
    attempts
        .iter()
        .filter(|attempt| attempt.outcome == "committed")
        .count()
        .min(1)
}

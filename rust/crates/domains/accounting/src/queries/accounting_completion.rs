//! Completion by stage: the evidence for each decision stage is reported. A pending or missing receipt from the owner never
//! counts as complete.

#[derive(Debug, PartialEq, Eq)]
pub enum Stage {
    Done,
    Pending,
    Missing,
}

pub fn complete(stages: &[(&str, Stage)]) -> bool {
    !stages.is_empty() && stages.iter().all(|(_, stage)| *stage == Stage::Done)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pending_receipt_is_not_complete() {
        assert!(!complete(&[
            ("recognised", Stage::Done),
            ("posted", Stage::Pending)
        ]));
        assert!(complete(&[
            ("recognised", Stage::Done),
            ("posted", Stage::Done)
        ]));
    }
}

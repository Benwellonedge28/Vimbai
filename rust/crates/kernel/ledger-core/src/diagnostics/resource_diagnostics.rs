//! A report of a check that ran out: which stage, how far it got and what it spent, so the person knows nothing was decided yet.

use crate::diagnostics::performance_evidence::WorkSpent;
use crate::resource_management::exhaustion::Exhaustion;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceReport {
    pub exhaustion: Exhaustion,
    pub spent: WorkSpent,
}

impl ResourceReport {
    pub fn sentence(&self) -> String {
        let done = self
            .exhaustion
            .last_finished
            .map_or_else(|| "nothing".to_owned(), |at| format!("{at} records"));
        format!(
            "The {} ran out of room after {done}; nothing has been decided yet.",
            self.exhaustion.stage
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn running_out_is_reported_as_undecided_with_how_far_it_got() {
        let report = ResourceReport {
            exhaustion: Exhaustion::at("chain walk", 2, 4),
            spent: WorkSpent {
                work: 90,
                peak_bytes: 0,
            },
        };
        assert_eq!(
            report.sentence(),
            "The chain walk ran out of room after 2 records; nothing has been decided yet."
        );
    }
}

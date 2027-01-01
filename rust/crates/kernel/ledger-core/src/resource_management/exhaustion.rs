//! What a check that ran out says: which stage it was in and the last record it finished. Running out is not a finding that the input
//! is wrong.

use crate::foundation::contracts::Coverage;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exhaustion {
    pub stage: &'static str,
    /// The last record finished, counted from 1; none when nothing was finished.
    pub last_finished: Option<u64>,
    pub coverage: Coverage,
}

impl Exhaustion {
    pub fn at(stage: &'static str, finished: u64, of: u64) -> Self {
        Self {
            stage,
            last_finished: (finished > 0).then_some(finished),
            coverage: Coverage::of(finished, of),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn running_out_after_two_of_four_names_the_stage_and_record_two_and_is_incomplete() {
        let stopped = Exhaustion::at("chain walk", 2, 4);
        assert_eq!(stopped.stage, "chain walk");
        assert_eq!(stopped.last_finished, Some(2));
        assert_eq!(stopped.coverage, Coverage::Partial { checked: 2, of: 4 });
        assert_eq!(Exhaustion::at("chain walk", 0, 4).last_finished, None);
    }
}

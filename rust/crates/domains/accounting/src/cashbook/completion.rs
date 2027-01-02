//! Cash completion stages: recorded, observed at the bank, matched, allocated and posted, each on its own owner's
//! evidence.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    Recorded,
    BankObserved,
    Matched,
    Allocated,
    Posted,
}

pub fn reached(evidence: &[(Stage, bool)]) -> Option<Stage> {
    let mut last = None;
    for (stage, held) in evidence {
        if !held {
            break;
        }
        last = Some(*stage);
    }
    last
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_stage_needs_its_own_evidence() {
        let evidence = [
            (Stage::Recorded, true),
            (Stage::BankObserved, true),
            (Stage::Matched, false),
            (Stage::Allocated, true),
        ];
        assert_eq!(reached(&evidence), Some(Stage::BankObserved));
    }
}

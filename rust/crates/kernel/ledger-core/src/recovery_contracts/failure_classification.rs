//! What kind of failure a recovery is answering: a crash, a lost answer, damaged data or missing data. Each needs its own evidence before
//! the ledger is trusted again.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    Crash,
    LostAnswer,
    Damaged,
    Missing,
}

/// What must be shown before the ledger is trusted again.
pub fn needs(failure: Failure) -> &'static str {
    match failure {
        Failure::Crash => "the history walks from genesis to its tip",
        Failure::LostAnswer => "the operation is found, or found absent, by reading",
        Failure::Damaged => "the damaged entries are named and restored from a verified copy",
        Failure::Missing => "the history reaches a trusted checkpoint",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_failure_names_the_evidence_it_needs() {
        let all = [
            Failure::Crash,
            Failure::LostAnswer,
            Failure::Damaged,
            Failure::Missing,
        ];
        for (at, one) in all.iter().enumerate() {
            for other in &all[at + 1..] {
                assert_ne!(needs(*one), needs(*other));
            }
        }
    }
}

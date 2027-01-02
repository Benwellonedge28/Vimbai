//! Revaluation: the valuation and the accounting presentation decisions are both needed before a revaluation intent is
//! made.

pub mod accounting_treatment;
pub mod measurement;

pub fn ready(valuation_decided: bool, presentation_decided: bool) -> bool {
    valuation_decided && presentation_decided
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_decisions_are_needed() {
        assert!(!ready(true, false));
        assert!(ready(true, true));
    }
}

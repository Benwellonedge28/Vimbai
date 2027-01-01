//! A statistical figure, such as headcount or floor area, is kept for reports. Having one gives no right to post a journal entry.

pub use crate::accounting_constraints::commitment_constraints::{is_posted, EffectClass};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_statistic_does_not_post() {
        assert!(!is_posted(EffectClass::Statistical));
    }
}

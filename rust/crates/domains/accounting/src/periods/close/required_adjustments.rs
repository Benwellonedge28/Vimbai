//! Adjustments at close: suggested, approved as posting intents, and verified as posted are three different states.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Adjustment {
    Suggested,
    ApprovedIntent,
    Posted,
}

pub fn outstanding(adjustments: &[Adjustment]) -> usize {
    adjustments
        .iter()
        .filter(|adjustment| **adjustment != Adjustment::Posted)
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_posted_adjustments_are_done() {
        assert_eq!(
            outstanding(&[
                Adjustment::Suggested,
                Adjustment::ApprovedIntent,
                Adjustment::Posted
            ]),
            2
        );
    }
}

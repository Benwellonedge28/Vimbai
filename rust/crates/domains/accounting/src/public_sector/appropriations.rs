//! Appropriations: the authorised budget ceiling and its revisions, by fund, instrument and fiscal period. An appropriation
//! is authority to spend, not cash.

use vimbai_common::Money;

pub struct Appropriation {
    pub fund: String,
    pub period: String,
    pub revisions: Vec<Money>,
}

impl Appropriation {
    pub fn ceiling(&self) -> Option<&Money> {
        self.revisions.last()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_latest_revision_sets_the_ceiling() {
        let money = |text: &str| Money::parse(text).unwrap();
        let appropriation = Appropriation {
            fund: "general".into(),
            period: "FY2027".into(),
            revisions: vec![money("100"), money("120")],
        };
        assert_eq!(appropriation.ceiling(), Some(&money("120")));
    }
}

//! Restatement from a correction: a dated restated version of the report or position, separate from earlier editions and
//! from the journal effects.

pub struct Restated {
    pub report: String,
    pub edition: u32,
    pub dated: String,
}

pub fn restated(report: &str, previous_edition: u32, dated: &str) -> Restated {
    Restated {
        report: report.into(),
        edition: previous_edition + 1,
        dated: dated.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restatement_is_a_new_dated_edition() {
        assert_eq!(restated("fy2026", 1, "2027-03-10").edition, 2);
    }
}

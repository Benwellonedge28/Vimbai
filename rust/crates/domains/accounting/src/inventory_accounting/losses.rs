//! Inventory losses: the loss observed, its approved measurement and the adjustment posted are separate, each with a
//! reason and a date.

use vimbai_common::Money;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Loss {
    pub observed_on: String,
    pub reason: String,
    pub measured: Option<Money>,
    pub posted: Option<String>,
}

pub fn stage(loss: &Loss) -> &'static str {
    match (&loss.measured, &loss.posted) {
        (_, Some(_)) => "posted",
        (Some(_), None) => "measured",
        (None, None) => "observed",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_stage_stands_alone() {
        let loss = Loss {
            observed_on: "2027-01-12".into(),
            reason: "water damage".into(),
            ..Loss::default()
        };
        assert_eq!(stage(&loss), "observed");
        assert_eq!(
            stage(&Loss {
                measured: Some(Money::parse("40").unwrap()),
                ..loss
            }),
            "measured"
        );
    }
}

//! Estimates in policy: the assumption's version, its evidence and the reason are kept apart from what is measured.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub enum Figure {
    Estimated {
        amount: Money,
        assumption_version: u32,
        reason: String,
    },
    Measured(Money),
}

pub fn best(estimate: Option<Figure>, measured: Option<Money>) -> Option<Figure> {
    measured.map(Figure::Measured).or(estimate)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_measurement_supersedes_but_does_not_rewrite_the_estimate() {
        let money = |text: &str| Money::parse(text).unwrap();
        let estimate = Figure::Estimated {
            amount: money("90"),
            assumption_version: 2,
            reason: "prior year usage".into(),
        };
        assert_eq!(
            best(Some(estimate), Some(money("97"))),
            Some(Figure::Measured(money("97")))
        );
    }
}

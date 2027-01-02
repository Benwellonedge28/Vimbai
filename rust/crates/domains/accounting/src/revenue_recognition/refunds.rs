//! Refunds: the expected refund estimate, the return that is actually eligible, and the refund verified as paid are kept
//! apart, with the adjustment linked on its own.

use vimbai_common::Money;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Refund {
    pub expected: Money,
    pub eligible_return: Option<Money>,
    pub settled: Option<Money>,
}

impl Refund {
    pub fn liability(&self) -> Money {
        match (&self.eligible_return, &self.settled) {
            (_, Some(paid)) => self
                .eligible_return
                .clone()
                .unwrap_or_else(|| self.expected.clone())
                .minus(paid),
            (Some(eligible), None) => eligible.clone(),
            (None, None) => self.expected.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_liability_follows_the_best_evidence() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            Refund {
                expected: money("50"),
                ..Refund::default()
            }
            .liability(),
            money("50")
        );
        assert_eq!(
            Refund {
                expected: money("50"),
                eligible_return: Some(money("30")),
                settled: None
            }
            .liability(),
            money("30")
        );
        assert_eq!(
            Refund {
                expected: money("50"),
                eligible_return: Some(money("30")),
                settled: Some(money("30"))
            }
            .liability(),
            Money::zero()
        );
    }
}

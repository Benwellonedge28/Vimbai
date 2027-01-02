//! The revenue schedule: time-based revenue is earned on approved performance evidence. For a milestone, time passing is
//! not enough.

use vimbai_common::Money;

pub enum Basis {
    OverTime { elapsed_share: Money },
    Milestone { achieved: bool },
}

pub fn earned(price: &Money, basis: &Basis, performance_evidence: bool) -> Money {
    if !performance_evidence {
        return Money::zero();
    }
    match basis {
        Basis::OverTime { elapsed_share } => price.times(elapsed_share),
        Basis::Milestone { achieved: true } => price.clone(),
        Basis::Milestone { achieved: false } => Money::zero(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elapsed_time_does_not_earn_a_milestone() {
        let price = Money::parse("1200").unwrap();
        assert_eq!(
            earned(
                &price,
                &Basis::OverTime {
                    elapsed_share: Money::parse("0.25").unwrap()
                },
                true
            ),
            Money::parse("300").unwrap()
        );
        assert_eq!(
            earned(&price, &Basis::Milestone { achieved: false }, true),
            Money::zero()
        );
        assert_eq!(
            earned(&price, &Basis::Milestone { achieved: true }, false),
            Money::zero()
        );
    }
}

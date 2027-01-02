//! Budgetary accounting: authorisation, allocation, commitment and consumption are separate measures, reconciled under the
//! policy in force.

use vimbai_common::Money;

pub struct Measures {
    pub authorised: Money,
    pub allocated: Money,
    pub committed: Money,
    pub consumed: Money,
}

pub fn available(measures: &Measures) -> Result<Money, String> {
    if measures.authorised.minus(&measures.allocated).is_negative() {
        return Err("More is allocated than was authorised.".into());
    }
    Ok(measures
        .allocated
        .minus(&measures.committed)
        .minus(&measures.consumed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_four_measures_stay_apart() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            available(&Measures {
                authorised: money("100"),
                allocated: money("80"),
                committed: money("30"),
                consumed: money("20")
            })
            .unwrap(),
            money("30")
        );
        assert!(available(&Measures {
            authorised: money("100"),
            allocated: money("120"),
            committed: money("0"),
            consumed: money("0")
        })
        .is_err());
    }
}

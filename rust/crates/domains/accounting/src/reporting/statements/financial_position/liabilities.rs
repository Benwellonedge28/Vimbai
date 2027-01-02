//! Liabilities on the statement: recognised liabilities only. Contingent and unverified obligations are kept apart and
//! shown as such.

use vimbai_common::Money;

pub enum Standing {
    Recognised,
    Contingent,
    Unverified,
}

pub fn split(items: &[(Standing, Money)]) -> (Money, Money) {
    let mut recognised = Money::zero();
    let mut aside = Money::zero();
    for (standing, amount) in items {
        match standing {
            Standing::Recognised => recognised = recognised.plus(amount),
            Standing::Contingent | Standing::Unverified => aside = aside.plus(amount),
        }
    }
    (recognised, aside)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contingent_obligations_stay_off_the_total() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            split(&[
                (Standing::Recognised, money("400")),
                (Standing::Contingent, money("50"))
            ]),
            (money("400"), money("50"))
        );
    }
}

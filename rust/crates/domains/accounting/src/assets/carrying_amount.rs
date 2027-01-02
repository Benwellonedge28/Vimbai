//! The carrying amount: cost plus verified capital changes, less posted depreciation and impairment, at a declared
//! as-of date. Revaluation evidence is kept separately.

use vimbai_common::Money;

pub struct Register {
    pub cost: Money,
    pub capital_changes: Vec<Money>,
    pub depreciation_posted: Vec<Money>,
    pub impairment_posted: Vec<Money>,
}

pub fn carrying(register: &Register, as_of: &str) -> (Money, String) {
    let add = |items: &[Money]| items.iter().fold(Money::zero(), |sum, item| sum.plus(item));
    let value = register
        .cost
        .plus(&add(&register.capital_changes))
        .minus(&add(&register.depreciation_posted))
        .minus(&add(&register.impairment_posted));
    (value, as_of.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carrying_amount_is_cost_less_posted_charges() {
        let money = |text: &str| Money::parse(text).unwrap();
        let register = Register {
            cost: money("120"),
            capital_changes: vec![money("30")],
            depreciation_posted: vec![money("10"), money("10")],
            impairment_posted: vec![money("5")],
        };
        assert_eq!(
            carrying(&register, "2027-01-31"),
            (money("125"), "2027-01-31".to_string())
        );
    }
}

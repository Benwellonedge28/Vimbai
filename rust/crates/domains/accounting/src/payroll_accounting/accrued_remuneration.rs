//! Accrued remuneration: pay earned but not yet paid, recognised under governance, whatever happens with the payroll's
//! settlement.

use vimbai_common::Money;

pub fn accrued(earned: &Money, paid: &Money) -> Money {
    earned.minus(paid).max_zero()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn earned_but_unpaid_is_owed() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(accrued(&money("3000"), &money("2000")), money("1000"));
    }
}

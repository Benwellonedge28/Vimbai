//! Equity movements: contributions, distributions, the result, transfers between reserves and corrections, each in its
//! own column so nothing is counted twice. A transfer between reserves changes no total.

use vimbai_common::Money;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Movement {
    Contribution,
    Distribution,
    Result,
    ReserveTransfer,
    Correction,
}

pub fn effect_on_total(movement: Movement, amount: &Money) -> Money {
    match movement {
        Movement::ReserveTransfer => Money::zero(),
        Movement::Distribution => amount.negate(),
        _ => amount.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reserve_transfer_changes_no_total() {
        let hundred = Money::parse("100").unwrap();
        assert_eq!(
            effect_on_total(Movement::ReserveTransfer, &hundred),
            Money::zero()
        );
        assert_eq!(
            effect_on_total(Movement::Distribution, &hundred),
            hundred.negate()
        );
    }
}

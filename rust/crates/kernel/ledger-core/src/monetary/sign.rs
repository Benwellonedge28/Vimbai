//! Signed movement: a debit moves an account up by its amount and a credit down. A negative movement comes from a credit; it is never a
//! negative figure on either side.

use vimbai_common::Money;

use crate::foundation::errors::LedgerError;
use crate::model::direction::Direction;

/// The signed movement of an amount on a side. The amount itself must be above zero.
pub fn signed(direction: Direction, amount: &Money) -> Result<Money, LedgerError> {
    if amount.is_negative() || amount.is_zero() {
        return Err(LedgerError::NegativeAmount { line: 0 });
    }
    Ok(match direction {
        Direction::Debit => amount.clone(),
        Direction::Credit => amount.negate(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_credit_moves_down_and_a_negative_figure_on_a_side_is_refused() {
        let five = Money::parse("5").unwrap();
        assert_eq!(signed(Direction::Debit, &five).unwrap(), five);
        assert_eq!(signed(Direction::Credit, &five).unwrap(), five.negate());
        assert!(signed(Direction::Debit, &five.negate()).is_err());
    }
}

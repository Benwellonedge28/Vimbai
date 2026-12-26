//! Taking the sign off an amount and putting it back.

use crate::errors::ValidationError;
use crate::Money;

/// Below nothing, nothing, or above nothing. It says nothing of debit and credit: which of those a minus means depends on the
/// account, and Ledger Core decides it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Direction {
    Negative,
    Zero,
    Positive,
}

/// A direction, and a size that is never below nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignedParts {
    direction: Direction,
    size: Money,
}

impl SignedParts {
    /// A size below nothing is refused, and so is a direction that contradicts the size.
    pub fn new(direction: Direction, size: Money) -> Result<Self, ValidationError> {
        if size.is_negative() {
            Err(ValidationError::OutOfRange)
        } else if size.is_zero() != (direction == Direction::Zero) {
            Err(ValidationError::Conflict)
        } else {
            Ok(SignedParts { direction, size })
        }
    }

    pub fn of(amount: &Money) -> Self {
        let direction = if amount.is_zero() {
            Direction::Zero
        } else if amount.is_negative() {
            Direction::Negative
        } else {
            Direction::Positive
        };
        SignedParts {
            direction,
            size: amount.abs(),
        }
    }

    pub fn direction(&self) -> Direction {
        self.direction
    }

    pub fn size(&self) -> &Money {
        &self.size
    }

    pub fn amount(&self) -> Money {
        match self.direction {
            Direction::Negative => self.size.negate(),
            Direction::Zero | Direction::Positive => self.size.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(text: &str) -> Money {
        Money::parse(text).expect("an amount")
    }

    #[test]
    fn an_amount_is_rebuilt_from_its_parts() {
        for (text, direction) in [
            ("-12.50", Direction::Negative),
            ("0.00", Direction::Zero),
            ("98765432109876543210.01", Direction::Positive),
        ] {
            let parts = SignedParts::of(&m(text));
            assert_eq!(parts.direction(), direction);
            assert_eq!(parts.amount(), m(text));
        }
    }

    #[test]
    fn a_minus_cannot_be_hidden_or_counted_twice() {
        let parts = |direction, size| SignedParts::new(direction, m(size)).map(|p| p.amount());
        assert_eq!(parts(Direction::Negative, "5"), Ok(m("-5")));
        assert_eq!(
            parts(Direction::Negative, "-5"),
            Err(ValidationError::OutOfRange)
        );
        assert_eq!(
            parts(Direction::Positive, "0"),
            Err(ValidationError::Conflict)
        );
        assert_eq!(parts(Direction::Zero, "5"), Err(ValidationError::Conflict));
    }
}

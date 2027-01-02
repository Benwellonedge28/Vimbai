//! Which side a line is on: debit or credit, and nothing else. A reversal swaps the side explicitly; the side is never read from the sign
//! of a figure as it happens to be shown.

use vimbai_common::Money;

use crate::foundation::errors::LedgerError;
use crate::model::line::Line;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Debit,
    Credit,
}

impl Direction {
    pub fn inverted(self) -> Self {
        match self {
            Self::Debit => Self::Credit,
            Self::Credit => Self::Debit,
        }
    }

    /// The side a line is on, and the amount on it. A line on both sides or neither has no side.
    pub fn of(line: &Line) -> Result<(Self, Money), LedgerError> {
        match (line.debit.is_zero(), line.credit.is_zero()) {
            (false, true) => Ok((Self::Debit, line.debit.clone())),
            (true, false) => Ok((Self::Credit, line.credit.clone())),
            _ => Err(LedgerError::LineNotSingleSided { line: 0 }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::line;

    #[test]
    fn a_side_is_read_from_the_line_and_a_reversal_swaps_it() {
        let (side, amount) = Direction::of(&line("1", "cash", "5", "0")).unwrap();
        assert_eq!(
            (side, amount),
            (Direction::Debit, Money::parse("5").unwrap())
        );
        assert_eq!(side.inverted(), Direction::Credit);
        assert_eq!(side.inverted().inverted(), Direction::Debit);
        assert!(Direction::of(&line("1", "cash", "0", "0")).is_err());
    }
}

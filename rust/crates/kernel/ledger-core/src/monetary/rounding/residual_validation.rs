//! A stated rounding residual must be the exact difference and point the stated way: rounding down leaves a residual of zero or more,
//! rounding up one of zero or less.

use vimbai_common::Money;

use crate::foundation::errors::LedgerError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Down,
    Up,
}

pub fn check_residual(
    exact: &Money,
    rounded: &Money,
    stated: &Money,
    direction: Direction,
) -> Result<(), LedgerError> {
    let actual = exact.minus(rounded);
    let points_right = match direction {
        Direction::Down => !actual.is_negative(),
        Direction::Up => actual.is_zero() || actual.is_negative(),
    };
    if actual != *stated || !points_right {
        return Err(LedgerError::CoverageMismatch);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_residual_must_be_exact_and_point_the_stated_way() {
        let m = |text: &str| Money::parse(text).unwrap();
        assert!(check_residual(&m("1.005"), &m("1.00"), &m("0.005"), Direction::Down).is_ok());
        assert!(check_residual(&m("1.005"), &m("1.01"), &m("-0.005"), Direction::Up).is_ok());
        assert!(check_residual(&m("1.005"), &m("1.01"), &m("-0.005"), Direction::Down).is_err());
        assert!(check_residual(&m("1.005"), &m("1.00"), &m("0.004"), Direction::Down).is_err());
    }
}

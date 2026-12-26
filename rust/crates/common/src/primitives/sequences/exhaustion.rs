//! The end of a sequence.

use crate::errors::ArithmeticError;

/// The number after `ordinal`, up to and including `last`. After that there is none: it never starts again from the beginning.
pub fn next_ordinal(ordinal: u64, last: u64) -> Result<u64, ArithmeticError> {
    match ordinal.checked_add(1) {
        Some(next) if next <= last => Ok(next),
        _ => Err(ArithmeticError::Overflow),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_finished_sequence_does_not_start_again() {
        assert_eq!(next_ordinal(8, 9), Ok(9));
        for (ordinal, last) in [(9, 9), (10, 9), (u64::MAX, u64::MAX)] {
            assert_eq!(next_ordinal(ordinal, last), Err(ArithmeticError::Overflow));
        }
    }
}

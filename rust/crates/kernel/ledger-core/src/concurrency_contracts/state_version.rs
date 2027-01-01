//! The edition of a piece of state a writer read before it asked to change it. If the state has moved on, the write is refused rather
//! than applied over what the writer never saw.

use crate::foundation::errors::LedgerError;
use crate::foundation::versions::StateEdition;

/// Refuses when `read` is not `current`.
pub fn expect_current(
    read: StateEdition,
    current: StateEdition,
) -> Result<StateEdition, LedgerError> {
    if read == current {
        Ok(StateEdition(current.0 + 1))
    } else {
        Err(LedgerError::ConflictingRepeat {
            operation: format!("read edition {}, now {}", read.0, current.0),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_write_based_on_an_old_reading_is_refused_and_a_current_one_moves_the_edition_on() {
        assert_eq!(
            expect_current(StateEdition(4), StateEdition(4)),
            Ok(StateEdition(5))
        );
        assert!(expect_current(StateEdition(3), StateEdition(4)).is_err());
    }
}

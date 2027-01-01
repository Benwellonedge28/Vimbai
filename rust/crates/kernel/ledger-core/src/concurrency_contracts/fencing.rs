//! A fence is the owner's token that a writer still holds the right to write. It is checked when the effect commits; a fence that was
//! current when the work was prepared but has since been replaced does not count.

use crate::foundation::errors::LedgerError;

pub fn check_fence(held: u64, current: u64) -> Result<(), LedgerError> {
    if held != current {
        return Err(LedgerError::IncomparableCut);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fence_replaced_since_preparation_stops_the_commit() {
        assert!(check_fence(7, 7).is_ok());
        assert!(check_fence(7, 8).is_err());
    }
}

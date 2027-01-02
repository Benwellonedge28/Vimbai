//! Evidence has an age. Evidence older than the owner allows for an operation is stale and does not stand, however good it once was.

use crate::foundation::errors::LedgerError;

/// Positions are the stream positions the evidence was issued at and is being used at.
pub fn check_fresh(issued_at: u64, used_at: u64, allowed_age: u64) -> Result<(), LedgerError> {
    if used_at < issued_at || used_at - issued_at > allowed_age {
        return Err(LedgerError::IncomparableCut);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_evidence_does_not_stand_and_evidence_from_the_future_is_refused() {
        assert!(check_fresh(10, 12, 5).is_ok());
        assert!(check_fresh(10, 20, 5).is_err());
        assert!(check_fresh(10, 9, 5).is_err());
    }
}

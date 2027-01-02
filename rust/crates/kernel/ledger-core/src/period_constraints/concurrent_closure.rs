//! A close and a posting racing for one period. Whichever commits first wins: a posting checked against an open period it read is
//! refused if the close committed before it; a close that commits after the posting covers it. Order comes from the editions, never from
//! clock readings.

use crate::foundation::errors::LedgerError;
use crate::foundation::versions::StateEdition;

/// A posting that read the period at `read` commits only if the period has not moved on.
pub fn posting_may_commit(read: StateEdition, now: StateEdition) -> Result<(), LedgerError> {
    if read == now {
        Ok(())
    } else {
        Err(LedgerError::IncomparableCut)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_posting_prepared_before_a_close_committed_is_stopped() {
        assert!(posting_may_commit(StateEdition(4), StateEdition(4)).is_ok());
        assert!(posting_may_commit(StateEdition(4), StateEdition(5)).is_err());
    }
}

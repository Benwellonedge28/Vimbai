//! Part of an entry is not reversed. The owner kept this rule on 2027-01-01: reverse the whole entry and post a new one.

use crate::foundation::errors::LedgerError;

/// Always refused, whatever is asked, so no caller can build a partial reversal through another door.
pub fn partial_reversal() -> Result<(), LedgerError> {
    Err(LedgerError::PartialReversalUnsupported)
}

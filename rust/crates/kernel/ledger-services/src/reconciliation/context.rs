//! Whose reconciliation this is and under which policy edition. The scope is checked again before each source is read; the policy
//! edition is the one the reconciliation started under, whatever is in force today.

use crate::foundation::{ServiceError, ServiceScope};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReconciliationContext {
    pub scope: ServiceScope,
    pub policy_edition: u64,
}

impl ReconciliationContext {
    pub fn may_read(&self, book: &str) -> Result<(), ServiceError> {
        if self.scope.book.as_str() == book {
            Ok(())
        } else {
            Err(ServiceError::OutOfScope)
        }
    }
}

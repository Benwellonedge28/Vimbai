//! A subsidiary ledger and its control account are compared only when read at one cut.

use crate::foundation::ServiceError;

pub fn paired(subledger_cut: u64, control_cut: u64) -> Result<u64, ServiceError> {
    if subledger_cut == control_cut {
        Ok(subledger_cut)
    } else {
        Err(ServiceError::IncompatibleCut)
    }
}

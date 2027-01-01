//! Corrections of corrections, in a single line from the original, by the ledger kernel's rule: no loops, no missing links.

use vimbai_ledger_core::corrections::restatement::correction_chain::check_chain;

use crate::foundation::ServiceError;

pub fn line(original: &str, chain: &[(String, String)]) -> Result<Vec<String>, ServiceError> {
    check_chain(original, chain).map_err(ServiceError::Ledger)
}

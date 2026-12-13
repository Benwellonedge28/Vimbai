//! Release a complete ledger integrity result within the configured disclosure budget.

use std::num::NonZeroUsize;

use serde_json::{json, Value};
use vimbai_store::StoreError;

use crate::resource_security::memory_requirements::require_json_bytes;

pub fn complete_integrity_report(
    mut report: Value,
    entries_captured: usize,
    byte_budget: NonZeroUsize,
) -> Result<Value, StoreError> {
    let complete = super::invariants::verification_complete(&report, entries_captured)?;
    report["entries_captured"] = json!(entries_captured);
    report["verification_complete"] = json!(complete);
    require_json_bytes(&report, byte_budget)?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn distinguishes_a_failed_verification_from_an_incomplete_walk() {
        let report = json!({"valid":false, "errors":["unexpected hash"], "entries_checked":2});
        let limit = NonZeroUsize::new(256).unwrap();
        let full = complete_integrity_report(report.clone(), 2, limit).unwrap();
        assert_eq!(full["verification_complete"], true);
        let stopped = complete_integrity_report(report, 3, limit).unwrap();
        assert_eq!(stopped["verification_complete"], false);
        let counterfeit = json!({"valid":true, "errors":[], "entries_checked":2});
        assert!(complete_integrity_report(counterfeit, 3, limit).is_err());
        let inconsistent = json!({"valid":true, "errors":["broken chain"], "entries_checked":2});
        assert!(complete_integrity_report(inconsistent, 2, limit).is_err());
    }
}

//! Ledger corrections: the original and the correction receipts are reconciled. The posted record is never changed, and the
//! correction never takes a new operation id in place of the original's.

pub struct Correction {
    pub corrects_operation: String,
    pub receipt: Option<String>,
}

pub fn reconcile(
    original_operation: &str,
    original_receipt: Option<&str>,
    correction: &Correction,
) -> Result<(), String> {
    if correction.corrects_operation != original_operation {
        return Err("The correction points at a different operation.".into());
    }
    if original_receipt.is_none() || correction.receipt.is_none() {
        return Err("Both the original and the correction need receipts.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_correction_points_at_its_original() {
        let correction = Correction {
            corrects_operation: "op-1".into(),
            receipt: Some("r2".into()),
        };
        assert!(reconcile("op-1", Some("r1"), &correction).is_ok());
        assert!(reconcile("op-9", Some("r1"), &correction).is_err());
    }
}

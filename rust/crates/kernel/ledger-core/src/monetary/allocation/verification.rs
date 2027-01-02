//! Checking a recorded allocation against the amount it claims to split: the same whole, and parts plus residual making it exactly. The
//! check makes no allocation of its own.

use vimbai_common::Money;

use crate::foundation::errors::LedgerError;
use crate::monetary::allocation::allocation_evidence::AllocationEvidence;
use crate::monetary::allocation::residuals::residual;

pub fn verify_allocation(
    original: &Money,
    evidence: &AllocationEvidence,
) -> Result<(), LedgerError> {
    if evidence.whole != *original || residual(original, &evidence.parts) != evidence.residual {
        return Err(LedgerError::CoverageMismatch);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_allocation_of_another_amount_does_not_verify() {
        let m = |text: &str| Money::parse(text).unwrap();
        let split =
            AllocationEvidence::new(m("10"), vec![m("3.33"), m("6.66")], m("0.01"), 1).unwrap();
        assert!(verify_allocation(&m("10"), &split).is_ok());
        assert!(verify_allocation(&m("11"), &split).is_err());
    }
}

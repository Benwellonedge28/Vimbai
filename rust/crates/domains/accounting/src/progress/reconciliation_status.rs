//! Reconciliation status as progress: open, matched, exception or approved complete, at the exact cut. Evidence from an
//! older cut needs a new revision, and two equal totals over different item ids remain a mismatch.

pub use crate::queries::reconciliation_status::{reconciled, Status};

pub fn current(evidence_cut: u64, cut: u64) -> Result<(), String> {
    if evidence_cut == cut {
        Ok(())
    } else {
        Err(format!(
            "The evidence is from cut {evidence_cut}; cut {cut} needs a new revision."
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stale_evidence_needs_a_new_revision() {
        assert!(current(1, 2).is_err());
        assert!(current(2, 2).is_ok());
    }
}

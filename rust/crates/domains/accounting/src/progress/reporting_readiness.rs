//! Reporting readiness as progress: ready only when the scope, policy, ledger and disclosure cuts agree. A ledger at C2 with
//! disclosures at C1 is stale.

pub use crate::queries::reporting_readiness::ready;

pub fn cuts_coherent(ledger_cut: &str, disclosure_cut: &str, policy_cut: &str) -> bool {
    ledger_cut == disclosure_cut && ledger_cut == policy_cut
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mismatched_cuts_are_not_ready() {
        assert!(!cuts_coherent("C2", "C1", "C2"));
        assert!(cuts_coherent("C2", "C2", "C2"));
    }
}

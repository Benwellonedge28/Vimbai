//! What a service was asked to rely on, kept apart from what its provider was seen to do. A feature a request names and a provider
//! did not show is reported as requested and unknown, never as supported.

use vimbai_ledger_core::foundation::capabilities::{supports, Capability};

use crate::foundation::results::Grade;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapabilityReport {
    pub requested: String,
    /// What was seen of it: `None` when the provider said nothing.
    pub observed: Option<bool>,
    pub grade: Grade,
}

/// A feature a request relies on, against what the provider was observed to offer.
pub fn observed(requested: &str, provider: Option<bool>) -> CapabilityReport {
    CapabilityReport {
        requested: requested.to_owned(),
        observed: provider,
        grade: match provider {
            Some(true) => Grade::Complete,
            Some(false) => Grade::Partial,
            None => Grade::Unknown,
        },
    }
}

/// What the ledger kernel in this build can verify, by the kernel's own word.
pub fn kernel_verifies() -> Vec<&'static str> {
    [
        (Capability::ChainWalk, "chain walk"),
        (Capability::CheckpointCheck, "checkpoint check"),
        (Capability::BalanceCheck, "balance check"),
        (Capability::WholeReversal, "whole reversal"),
        (Capability::MerkleProofs, "Merkle proofs"),
        (Capability::PrivacyProofs, "privacy proofs"),
        (Capability::PartialReversal, "partial reversal"),
    ]
    .into_iter()
    .filter(|(capability, _)| supports(*capability))
    .map(|(_, name)| name)
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_feature_the_provider_said_nothing_of_is_requested_and_unknown() {
        let report = observed("snapshot C", None);
        assert_eq!(report.requested, "snapshot C");
        assert_eq!(report.observed, None);
        assert_eq!(report.grade, Grade::Unknown);
        assert!(kernel_verifies().contains(&"chain walk"));
        assert!(!kernel_verifies().contains(&"partial reversal"));
    }
}

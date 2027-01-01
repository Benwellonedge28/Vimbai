//! What this build can verify, stated so a caller never assumes more. These are verification profiles, not what anyone has paid for.

use crate::canonicalisation::version::FormatVersion;
use crate::foundation::versions::SUPPORTED_FORMATS;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Capability {
    /// Each entry's commitment and its link to the one before.
    ChainWalk,
    /// A history checked against a checkpoint.
    CheckpointCheck,
    /// A kept balance checked against its entries.
    BalanceCheck,
    /// Reversals, whole only.
    WholeReversal,
    /// Merkle inclusion and consistency proofs. Not built.
    MerkleProofs,
    /// Proofs that reveal nothing else. Not built.
    PrivacyProofs,
    /// Reversing part of an entry. Refused by the owner's decision.
    PartialReversal,
}

/// True when this build can do it.
pub fn supports(capability: Capability) -> bool {
    matches!(
        capability,
        Capability::ChainWalk
            | Capability::CheckpointCheck
            | Capability::BalanceCheck
            | Capability::WholeReversal
    )
}

/// True when this build can verify an entry stamped under `format`.
pub fn verifies_format(format: FormatVersion) -> bool {
    SUPPORTED_FORMATS.contains(&format)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_not_built_or_not_allowed_is_not_claimed() {
        assert!(supports(Capability::CheckpointCheck));
        assert!(!supports(Capability::MerkleProofs));
        assert!(!supports(Capability::PrivacyProofs));
        assert!(!supports(Capability::PartialReversal));
        assert!(verifies_format(FormatVersion::One));
    }
}

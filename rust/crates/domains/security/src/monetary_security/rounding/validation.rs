//! Recompute the complete evidence against the expected trusted policy and operation input.

use std::num::NonZeroUsize;

use vimbai_store::{read::refused, StoreError};

use super::{
    evidence::{capture, RoundingEvidence},
    policy_binding::RoundingPolicy,
};

pub fn verify(
    policy: &RoundingPolicy<'_>,
    expected_input: &str,
    evidence: &RoundingEvidence,
    digits: NonZeroUsize,
) -> Result<(), StoreError> {
    if &capture(policy, policy.currency, expected_input, digits)? != evidence {
        return Err(refused("security.money.rounding_evidence_mismatch"));
    }
    Ok(())
}

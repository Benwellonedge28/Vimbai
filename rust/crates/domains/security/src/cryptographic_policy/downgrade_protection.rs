//! Compare the envelope algorithm to trusted policy before signature verification.

use serde_json::Value;
use vimbai_store::{read::refused, StoreError};

use super::{algorithm_policy, domain_separation::DocumentPurpose};

pub(crate) fn require_expected(
    envelope: &Value,
    purpose: DocumentPurpose,
) -> Result<(), StoreError> {
    let expected = algorithm_policy::required_signature(purpose).wire_name();
    if envelope["algorithm"].as_str() != Some(expected) {
        return Err(refused("unexpected security document signature algorithm"));
    }
    Ok(())
}

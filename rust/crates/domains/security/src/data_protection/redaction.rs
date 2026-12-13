//! Project only the operator-approved recovery evidence.

use serde_json::Value;
use vimbai_store::StoreError;

use super::{disclosure_policy::EvidenceDisclosure, minimisation};

pub(super) fn recovery_evidence(
    evidence: Value,
    disclosure: EvidenceDisclosure,
) -> Result<Value, StoreError> {
    match disclosure {
        EvidenceDisclosure::Summary => minimisation::evidence_summary(&evidence),
        EvidenceDisclosure::ScopedEvidence => Ok(evidence),
    }
}

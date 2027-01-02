//! Judging a manifest: the grade it supports, and every reason it falls short. A required piece withheld is never a pass.

use crate::financial_evidence::completeness::of;
use crate::financial_evidence::evidence_manifest::Manifest;
use crate::foundation::completeness::Completeness;
use crate::foundation::results::Grade;

pub fn judge(manifest: &Manifest, required: &[&str]) -> (Grade, Vec<String>) {
    let coverage = of(manifest, required);
    let mut limits: Vec<String> = coverage
        .missing
        .iter()
        .map(|id| format!("{id} is required and not held"))
        .collect();
    limits.extend(
        manifest
            .unavailable
            .iter()
            .map(|id| format!("{id} could not be had")),
    );
    let has_receipt = manifest
        .held
        .iter()
        .any(|(_, kind)| kind.proves_an_effect());
    let grade = match (coverage.completeness, limits.is_empty(), has_receipt) {
        (Completeness::Complete, true, true) => Grade::Verified,
        (Completeness::Complete, true, false) => Grade::Complete,
        (Completeness::Unknown, _, _) => Grade::Unknown,
        _ => Grade::Partial,
    };
    (grade, limits)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::financial_evidence::evidence_reference::EvidenceRef;
    use crate::financial_evidence::evidence_type::EvidenceType;

    fn held(id: &str, kind: EvidenceType) -> (EvidenceRef, EvidenceType) {
        (EvidenceRef::new("ledger", id, 1).unwrap(), kind)
    }

    #[test]
    fn a_receipt_verifies_and_an_observation_alone_only_completes() {
        let with_receipt = Manifest {
            edition: 1,
            held: vec![held("e1", EvidenceType::Receipt)],
            unavailable: vec![],
        };
        assert_eq!(judge(&with_receipt, &["e1"]).0, Grade::Verified);
        let said = Manifest {
            edition: 1,
            held: vec![held("e1", EvidenceType::Observation)],
            unavailable: vec![],
        };
        assert_eq!(judge(&said, &["e1"]).0, Grade::Complete);
        let withheld = Manifest {
            edition: 1,
            held: vec![held("e1", EvidenceType::Receipt)],
            unavailable: vec!["e2".into()],
        };
        assert_eq!(judge(&withheld, &["e1"]).0, Grade::Partial);
    }
}

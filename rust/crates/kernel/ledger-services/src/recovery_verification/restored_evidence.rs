//! Evidence in the copy points to the same revisions as in the source.

use crate::financial_evidence::evidence_reference::EvidenceRef;

pub fn differing<'a>(source: &'a [EvidenceRef], restored: &[EvidenceRef]) -> Vec<&'a EvidenceRef> {
    source
        .iter()
        .filter(|reference| !restored.contains(reference))
        .collect()
}

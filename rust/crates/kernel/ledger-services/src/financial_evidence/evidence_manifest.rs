//! The evidence for a figure, listed in one edition: what is held, and what was expected and could not be had. Being listed proves
//! nothing by itself.

use crate::financial_evidence::evidence_reference::EvidenceRef;
use crate::financial_evidence::evidence_type::EvidenceType;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Manifest {
    pub edition: u64,
    pub held: Vec<(EvidenceRef, EvidenceType)>,
    pub unavailable: Vec<String>,
}

impl Manifest {
    pub fn ids(&self) -> Vec<&str> {
        self.held
            .iter()
            .map(|(reference, _)| reference.id.as_str())
            .collect()
    }
}

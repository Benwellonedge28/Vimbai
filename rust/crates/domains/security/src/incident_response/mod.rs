//! Scope incident remediation and require signed evidence before closing it.

pub mod classification;
mod containment;
pub mod escalation;
pub mod evidence_preservation;
pub mod incident;
pub mod notification_requirements;
mod playbooks;
mod recovery_requirements;
mod remediation;
pub mod severity;
mod triage;

pub use classification::Category;
pub use evidence_preservation::{AttestationTrust, Checkpoint, EvidencePolicy, ATTESTATION_KIND};
pub use incident::{Incident, Phase};
pub use notification_requirements::NoticePolicy;
pub use severity::Severity;

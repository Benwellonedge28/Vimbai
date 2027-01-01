//! Evidence behind a financial figure: what it is, where it came from, which entry, account, transaction, approval, correction, policy
//! and cut it is bound to, gathered in a manifest and judged. A bundle of evidence grants nothing.

pub mod account_binding;
pub mod approval_binding;
pub mod completeness;
pub mod correction_binding;
pub mod evidence_manifest;
pub mod evidence_reference;
pub mod evidence_type;
pub mod integrity_binding;
pub mod journal_binding;
pub mod policy_binding;
pub mod provenance;
pub mod reader;
pub mod snapshot_binding;
pub mod source_binding;
pub mod transaction_binding;
pub mod verification;

pub use evidence_manifest::Manifest;
pub use evidence_reference::EvidenceRef;

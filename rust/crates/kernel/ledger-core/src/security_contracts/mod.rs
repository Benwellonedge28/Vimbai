//! What the kernel takes from Security, as references only: who asked, and under which decision. The kernel authenticates and authorises
//! nothing itself.

pub mod actor_reference;
pub mod approval_binding;
pub mod authorisation_binding;
pub mod commit_requirements;
pub mod disclosure_constraints;
pub mod evidence_freshness;
pub mod integrity_requirements;
pub mod key_reference;
pub mod policy_binding;
pub mod replay_constraints;
pub mod scope_constraints;
pub mod signature_evidence;
pub mod source_binding;
pub mod transaction_binding;
pub mod verification;

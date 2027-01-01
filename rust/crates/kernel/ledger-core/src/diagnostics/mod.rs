//! What the kernel reports about a refusal or a check, and nothing more: its kind, the rule it upholds, how much it matters, a safe
//! description and the work it took. Diagnostics never decide or change a result.

pub mod error_codes;
pub mod invariant_reference;
pub mod machine_readable;
pub mod performance_evidence;
pub mod redaction;
pub mod remediation;
pub mod resource_diagnostics;
pub mod severity;
pub mod validation_context;
pub mod verification_summary;

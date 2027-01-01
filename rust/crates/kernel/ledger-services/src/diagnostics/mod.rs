//! What the services say about their own running: stable error codes, safe context, and measures of work, with anything the caller
//! may not see taken out first. Diagnostics change nothing.

pub mod completeness_diagnostics;
pub mod correlation_reference;
pub mod error_codes;
pub mod error_context;
pub mod integrity_diagnostics;
pub mod lifecycle_diagnostics;
pub mod performance_metrics;
pub mod query_diagnostics;
pub mod reconciliation_diagnostics;
pub mod redaction;
pub mod remediation;
pub mod resource_diagnostics;
pub mod severity;

pub use error_codes::code;

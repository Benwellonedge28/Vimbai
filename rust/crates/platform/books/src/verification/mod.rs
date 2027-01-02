//! Verifying a Book package: its format, manifest, components, content, completeness, envelope and signatures, a backup
//! chain and the ledger evidence it carries. Each check reports on its own with its source, and the overall trust is
//! the least of them.

pub mod backup_chain;
pub mod completeness_verification;
pub mod component_verification;
pub mod content_verification;
pub mod envelope_verification;
pub mod format_verification;
pub mod ledger_evidence;
pub mod manifest_verification;
pub mod report;
pub mod signature_verification;
pub mod trust_status;

/// One check's result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Check {
    pub name: &'static str,
    pub passed: bool,
    pub detail: String,
}

impl Check {
    pub fn from<E: std::fmt::Display>(name: &'static str, result: Result<(), E>) -> Self {
        match result {
            Ok(()) => Check {
                name,
                passed: true,
                detail: String::new(),
            },
            Err(error) => Check {
                name,
                passed: false,
                detail: error.to_string(),
            },
        }
    }
}

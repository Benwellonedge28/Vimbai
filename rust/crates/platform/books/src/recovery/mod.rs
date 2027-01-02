//! Recovering from what went wrong: damaged content, incomplete containers, exports, imports, backups, migrations and
//! restorations that stopped part way, and staging left behind. Each keeps the original operation and says how far it
//! got; nothing interrupted is ever reported as a success.

pub mod damaged_content;
pub mod incomplete_container;
pub mod interrupted_backup;
pub mod interrupted_export;
pub mod interrupted_import;
pub mod interrupted_migration;
pub mod interrupted_restoration;
pub mod orphaned_staging;
pub mod reconciliation;
pub mod recovery_plan;
pub mod recovery_report;

/// An operation that stopped, as found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Interrupted {
    pub operation: String,
    pub kind: &'static str,
    pub done: usize,
    pub total: usize,
}

impl Interrupted {
    pub fn finished(&self) -> bool {
        self.total > 0 && self.done == self.total
    }

    /// What is left to do: resume from where it stopped, under the same operation id.
    pub fn resume_from(&self) -> usize {
        self.done
    }
}

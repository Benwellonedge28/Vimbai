//! The policies a Book declares (accounting, backup, jurisdiction, portability, privacy, retention, security,
//! sharing), kept apart from the decision that applies now, which each policy's owner resolves. Books records which
//! policy a Book points at and whether that record is planned, applied or verified; it does not implement the policy.

use crate::contracts::{Binding, Stage};

pub mod accounting;
pub mod backup;
pub mod jurisdiction;
pub mod portability;
pub mod privacy;
pub mod references;
pub mod resolution;
pub mod retention;
pub mod security;
pub mod sharing;
pub mod validation;

/// The kinds of policy a Book declares.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Category {
    Accounting,
    Backup,
    Jurisdiction,
    Portability,
    Privacy,
    Retention,
    Security,
    Sharing,
}

/// A Book's record that it follows a policy, at an edition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicyRecord {
    pub category: Category,
    pub binding: Binding,
    /// The owner's id for the policy.
    pub policy: String,
    pub edition: u32,
    pub stage: Stage,
    /// Whether the owner independently confirmed the record.
    pub verified: bool,
}

impl PolicyRecord {
    /// Whether this record is in effect for the Book and edition asked about.
    pub fn in_effect(&self, asked: &Binding) -> bool {
        self.binding == *asked && self.stage == Stage::Applied && self.verified
    }
}

#[cfg(test)]
pub(crate) fn record(category: Category, stage: Stage, verified: bool) -> PolicyRecord {
    use crate::foundation::identity::BookId;
    PolicyRecord {
        category,
        binding: Binding::new(&BookId::parse("b").unwrap(), 1),
        policy: "p".into(),
        edition: 1,
        stage,
        verified,
    }
}

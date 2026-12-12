//! Require corrective action receipts after the affected scope is contained.

use super::{playbooks, Category, Checkpoint};

pub(super) fn required(category: Category) -> &'static [Checkpoint] {
    playbooks::for_category(category).remediation
}

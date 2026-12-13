//! Require the configured containment receipts for the incident's playbook.

use super::{playbooks, Category, Checkpoint};

pub(super) fn required(category: Category) -> &'static [Checkpoint] {
    playbooks::for_category(category).containment
}

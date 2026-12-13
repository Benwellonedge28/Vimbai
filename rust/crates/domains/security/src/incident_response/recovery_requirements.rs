//! Require independent verification of recovery against the applicable playbook.

use super::{playbooks, Category, Checkpoint};

pub(super) fn required(category: Category) -> &'static [Checkpoint] {
    playbooks::for_category(category).recovery
}

//! What a backup of a Book covers: which components, bound to the Book and edition, planned until it runs.

use crate::contracts::{Binding, Stage};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackupDefinition {
    pub binding: Binding,
    pub components: Vec<String>,
    pub stage: Stage,
}

impl BackupDefinition {
    pub fn ran(&self) -> bool {
        self.stage == Stage::Applied
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::identity::BookId;

    #[test]
    fn a_planned_backup_has_not_run() {
        let definition = BackupDefinition {
            binding: Binding::new(&BookId::parse("b").unwrap(), 1),
            components: vec!["ledger".into()],
            stage: Stage::Planned,
        };
        assert!(!definition.ran());
    }
}

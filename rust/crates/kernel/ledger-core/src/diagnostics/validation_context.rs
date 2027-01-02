//! The context a check ran in, reported beside its result: which Book, which operation, under which versions, and how much of the
//! input it covered. A check that covered part of its input says so.

use crate::foundation::scope::LedgerScope;
use crate::foundation::versions::Versions;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidationContext {
    pub scope: LedgerScope,
    pub operation: Option<String>,
    pub versions: Versions,
    /// How many of the records given were checked, and of how many.
    pub checked: u64,
    pub of: u64,
}

impl ValidationContext {
    pub fn complete(&self) -> bool {
        self.checked == self.of
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::identifiers::BookId;
    use crate::foundation::versions::{SchemaVersion, StateEdition};

    #[test]
    fn a_check_that_covered_part_of_its_input_is_not_complete() {
        let context = ValidationContext {
            scope: LedgerScope::book(BookId::new("b").unwrap()),
            operation: None,
            versions: Versions {
                schema: SchemaVersion(1),
                state: StateEdition(1),
                policy: None,
            },
            checked: 9,
            of: 10,
        };
        assert!(!context.complete());
        assert!(ValidationContext {
            checked: 10,
            ..context
        }
        .complete());
    }
}

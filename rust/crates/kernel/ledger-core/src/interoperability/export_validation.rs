//! An export holds only what the reader was allowed to see, with private fields taken out before it is written. An export of part of a
//! Book says so, and never claims to be enough to restore the Book.

use std::collections::BTreeSet;

#[derive(Debug, PartialEq, Eq)]
pub struct ExportCheck {
    pub outside_selection: Vec<String>,
    pub private_fields_left: Vec<String>,
    pub enough_to_restore: bool,
}

pub fn check_export(
    selected: &BTreeSet<String>,
    exported: &BTreeSet<String>,
    whole_book: &BTreeSet<String>,
    fields: &[&str],
    private: &[&str],
) -> ExportCheck {
    ExportCheck {
        outside_selection: exported.difference(selected).cloned().collect(),
        private_fields_left: fields
            .iter()
            .filter(|one| private.contains(one))
            .map(|one| (*one).to_owned())
            .collect(),
        enough_to_restore: exported == whole_book,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_partial_export_is_never_enough_to_restore_and_private_fields_are_caught() {
        let set = |all: &[&str]| {
            all.iter()
                .map(|one| (*one).to_owned())
                .collect::<BTreeSet<_>>()
        };
        let result = check_export(
            &set(&["e1"]),
            &set(&["e1"]),
            &set(&["e1", "e2"]),
            &["amount", "tax_id"],
            &["tax_id"],
        );
        assert!(!result.enough_to_restore);
        assert_eq!(result.private_fields_left, vec!["tax_id".to_owned()]);
        assert!(result.outside_selection.is_empty());
    }
}

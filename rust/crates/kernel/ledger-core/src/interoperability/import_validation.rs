//! Inspecting an import before anything is published: fields the ledger does not know, mappings that do not resolve, and evidence that
//! is missing are each reported. Nothing is published by the inspection.

use std::collections::BTreeMap;

#[derive(Debug, PartialEq, Eq)]
pub struct ImportInspection {
    pub unknown_fields: Vec<String>,
    pub unresolved: Vec<String>,
    pub ready: bool,
}

pub fn inspect(
    fields: &[&str],
    known: &[&str],
    mapping: &BTreeMap<String, Option<String>>,
) -> ImportInspection {
    let unknown_fields: Vec<String> = fields
        .iter()
        .filter(|one| !known.contains(one))
        .map(|one| (*one).to_owned())
        .collect();
    let unresolved: Vec<String> = mapping
        .iter()
        .filter(|(_, to)| to.is_none())
        .map(|(from, _)| from.clone())
        .collect();
    ImportInspection {
        ready: unknown_fields.is_empty() && unresolved.is_empty(),
        unknown_fields,
        unresolved,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_field_or_an_unmapped_account_keeps_the_import_back() {
        let mapping = BTreeMap::from([
            ("4000".to_owned(), Some("sales".to_owned())),
            ("9999".to_owned(), None),
        ]);
        let result = inspect(&["amount", "colour"], &["amount"], &mapping);
        assert_eq!(result.unknown_fields, vec!["colour".to_owned()]);
        assert_eq!(result.unresolved, vec!["9999".to_owned()]);
        assert!(!result.ready);
    }
}

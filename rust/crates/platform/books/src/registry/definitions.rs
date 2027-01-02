//! The registry's view of the definitions: one per launch profile, keyed by its stable id.

use std::collections::BTreeMap;

use crate::foundation::book_type::BookTypeId;
use crate::types::definition::{self, Definition};

/// Every definition by its stable id.
pub fn by_id() -> BTreeMap<&'static str, Definition> {
    definition::all()
        .into_iter()
        .map(|one| (one.profile.id(), one))
        .collect()
}

/// The definition a stable id names.
pub fn find(id: &str) -> Option<Definition> {
    BookTypeId::parse(id).ok().map(definition::of)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn six_definitions_keep_six_ids() {
        let all = by_id();
        assert_eq!(all.len(), 6);
        assert_eq!(
            find(BookTypeId::Community.id()).unwrap().profile,
            BookTypeId::Community
        );
        assert!(find("community").is_none());
    }
}

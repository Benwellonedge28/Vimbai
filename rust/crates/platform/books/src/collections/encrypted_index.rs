//! A collection's index, bound to the collection and the edition it was built from. The index shows where entries are;
//! it is not proof the collection is complete or that the reader may see them, and entries not qualified are not shown.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub record: String,
    pub qualified: bool,
}

pub fn shown(entries: &[Entry], index_edition: u32, collection_edition: u32) -> Vec<&str> {
    if index_edition != collection_edition {
        return Vec::new();
    }
    entries
        .iter()
        .filter(|entry| entry.qualified)
        .map(|entry| entry.record.as_str())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stale_index_or_unqualified_entry_shows_nothing() {
        let entries = [
            Entry {
                record: "r1".into(),
                qualified: true,
            },
            Entry {
                record: "r2".into(),
                qualified: false,
            },
        ];
        assert_eq!(shown(&entries, 2, 2), ["r1"]);
        assert!(shown(&entries, 1, 2).is_empty());
    }
}

//! An entry's committed facts and the notes people add later are kept apart. A note added after commit never changes the committed
//! entry or its stamp.

use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Annotations {
    notes: BTreeMap<String, String>,
}

impl Annotations {
    pub fn note(&mut self, key: &str, value: &str) {
        self.notes.insert(key.to_owned(), value.to_owned());
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.notes.get(key).map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrity::genesis::genesis;
    use crate::integrity::hash_chains::commit_entry;
    use crate::tests::{budget, entry, line, scope};

    #[test]
    fn a_note_added_later_leaves_the_stamp_unchanged() {
        let one = entry(
            "b",
            "e1",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        let start = genesis(&scope("b"), &mut budget()).unwrap();
        let before = commit_entry(&one, 1, start, &mut budget()).unwrap();
        let mut notes = Annotations::default();
        notes.note("colour", "green");
        assert_eq!(notes.get("colour"), Some("green"));
        assert_eq!(commit_entry(&one, 1, start, &mut budget()).unwrap(), before);
    }
}

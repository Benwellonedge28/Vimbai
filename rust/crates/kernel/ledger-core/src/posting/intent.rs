//! What a caller wants posted, before anything is saved: the entry with its lines in the order given and the source that asked for it.
//! An intent is not a result; it has no receipt and no approval.

use crate::journal::source::EntrySource;
use crate::model::entry::Entry;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PostingIntent {
    pub entry: Entry,
    pub source: EntrySource,
}

impl PostingIntent {
    pub fn line_order(&self) -> Vec<&str> {
        self.entry.lines.iter().map(|one| one.id.as_str()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn an_intent_keeps_its_lines_in_the_order_given() {
        let wanted = PostingIntent {
            entry: entry(
                "b",
                "e",
                vec![line("2", "sales", "0", "5"), line("1", "cash", "5", "0")],
            ),
            source: EntrySource {
                namespace: "sales".into(),
                id: "inv-1".into(),
                revision: 1,
            },
        };
        assert_eq!(wanted.line_order(), vec!["2", "1"]);
    }
}

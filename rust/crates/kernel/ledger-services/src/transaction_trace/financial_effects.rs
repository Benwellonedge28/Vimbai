//! What a traced entry did to the Book: posted, still a draft, or reversed, each said apart.

use crate::journal_read::journal_reader::JournalRecord;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    Draft,
    Posted,
    Reversed { by: String },
}

pub fn of(entry: &JournalRecord, reversed_by: Option<&str>) -> Effect {
    match (entry.posted(), reversed_by) {
        (false, _) => Effect::Draft,
        (true, Some(by)) => Effect::Reversed { by: by.to_owned() },
        (true, None) => Effect::Posted,
    }
}

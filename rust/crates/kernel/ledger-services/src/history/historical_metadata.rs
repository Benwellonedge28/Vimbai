//! What was said of a record when it was made, kept apart from notes added later and from today's rules.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Said {
    AtTheTime(String),
    AddedLater { at: String, note: String },
}

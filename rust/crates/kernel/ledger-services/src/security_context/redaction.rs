//! A value shown, hidden, missing or not valid; hidden is never shown as empty or as zero.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shown<T> {
    Value(T),
    Hidden,
    Missing,
    Invalid,
}

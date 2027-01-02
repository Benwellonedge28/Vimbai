//! A cause the evidence supports, one it only allows, or none known; each said as such.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cause {
    Shown(String),
    Possible(String),
    Unknown,
}

pub fn of_duplicate(entries: usize) -> Cause {
    if entries > 1 {
        Cause::Possible("the same transaction may have been posted twice".into())
    } else {
        Cause::Unknown
    }
}

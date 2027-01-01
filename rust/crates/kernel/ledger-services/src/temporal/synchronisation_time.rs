//! When a device heard of a change. Hearing of it later does not move when it was committed.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heard {
    pub committed: String,
    pub received: String,
}

//! The policy edition a figure was made under, kept apart from the permission that lets someone read it today.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolicyBinding {
    pub policy: String,
    pub edition: u64,
}

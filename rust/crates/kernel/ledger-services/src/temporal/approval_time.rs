//! When something was approved: a fact about who agreed, not proof it was posted.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Approved {
    pub by: String,
    pub at: String,
}

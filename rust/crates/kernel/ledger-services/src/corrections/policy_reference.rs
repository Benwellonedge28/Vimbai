//! The accounting policy edition the correction was chosen under.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChosenUnder {
    pub policy: String,
    pub edition: u64,
}

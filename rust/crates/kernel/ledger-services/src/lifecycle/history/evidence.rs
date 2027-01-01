//! What backs a move: who made it and the revision approved, by reference, not a copy of anything confidential.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MoveEvidence {
    pub actor: String,
    pub revision: u64,
    pub receipt: Option<String>,
}

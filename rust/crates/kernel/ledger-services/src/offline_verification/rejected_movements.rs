//! Work the server refused, with what it was meant to do and why it was refused. A refusal reverses nothing already posted.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rejected {
    pub operation: String,
    pub meant: String,
    pub reason: String,
}

//! What a piece of evidence is. Someone saying a thing happened, a receipt that it did, a decision and a check are different, and a
//! kind this build does not know is kept but proves nothing.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EvidenceType {
    Observation,
    Receipt,
    Decision,
    Verification,
    Unknown(String),
}

impl EvidenceType {
    pub fn of(word: &str) -> Self {
        match word {
            "observation" => Self::Observation,
            "receipt" => Self::Receipt,
            "decision" => Self::Decision,
            "verification" => Self::Verification,
            other => Self::Unknown(other.to_owned()),
        }
    }

    /// Only a receipt proves a financial effect happened.
    pub fn proves_an_effect(&self) -> bool {
        *self == Self::Receipt
    }
}

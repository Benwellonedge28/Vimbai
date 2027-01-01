//! What a byte string is for. Bytes made for one purpose never verify as another.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    Journal,
    Transaction,
    Receipt,
    Checkpoint,
    Genesis,
}

impl Purpose {
    pub fn code(self) -> u8 {
        match self {
            Self::Journal => 1,
            Self::Transaction => 2,
            Self::Receipt => 3,
            Self::Checkpoint => 4,
            Self::Genesis => 5,
        }
    }
}

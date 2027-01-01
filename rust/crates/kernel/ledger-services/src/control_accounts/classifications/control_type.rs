//! A control account's kind, from the catalogue. A word the catalogue does not hold is kept as unknown, never matched to a near one.

use crate::control_accounts::classifications::catalogue::CONTROL_TYPES;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ControlType {
    Known(&'static str),
    Unknown(String),
}

impl ControlType {
    pub fn of(word: &str) -> Self {
        CONTROL_TYPES
            .iter()
            .find(|known| **known == word)
            .map_or_else(
                || Self::Unknown(word.to_owned()),
                |known| Self::Known(known),
            )
    }
}

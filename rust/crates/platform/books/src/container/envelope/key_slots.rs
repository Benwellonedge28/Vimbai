//! The key slots an envelope lists: each with its type, the owner reference and edition, and separately whether the
//! owner qualified it. An unknown slot type is unsupported; it is never treated as a recipient.

use crate::contracts::Outcome;
use crate::errors::BookError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotType {
    Recipient,
    Device,
    Institutional,
    Password,
    Recovery,
}

impl SlotType {
    pub fn parse(name: &str) -> Result<Self, BookError> {
        match name {
            "recipient" => Ok(SlotType::Recipient),
            "device" => Ok(SlotType::Device),
            "institutional" => Ok(SlotType::Institutional),
            "password" => Ok(SlotType::Password),
            "recovery" => Ok(SlotType::Recovery),
            other => Err(BookError::UnsupportedEdition(format!(
                "{other} is not a key slot this version reads."
            ))),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slot {
    pub slot_type: SlotType,
    pub owner_ref: String,
    pub edition: u32,
    /// The key owner's answer about this slot, kept apart from the slot's own description.
    pub qualification: Outcome<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_slot_type_is_not_a_recipient() {
        assert_eq!(SlotType::parse("device").unwrap(), SlotType::Device);
        assert!(SlotType::parse("everyone").is_err());
    }
}

//! The key envelopes in a container: for each recipient, device, institution, password or recovery slot, the original
//! slot type and edition beside the key owner's separate result. A required slot that is missing stays missing, and no
//! envelope issues access.

use crate::contracts::Outcome;

pub mod device_slot;
pub mod institutional_slot;
pub mod key_reference;
pub mod password_slot;
pub mod recipient_slot;
pub mod recovery_slot;
pub mod rewrapping;
pub mod validation;
pub mod wrapping;

/// Whether a slot's key owner result qualifies it.
pub fn qualified(result: &Outcome<String>) -> bool {
    result.is_qualified()
}

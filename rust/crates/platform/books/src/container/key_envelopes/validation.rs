//! Checking a container's key envelopes: each required slot type is there, and which are qualified is reported
//! separately. A missing required slot is named.

use crate::container::envelope::key_slots::{Slot, SlotType};
use crate::errors::BookError;

pub fn check(slots: &[Slot], required: &[SlotType]) -> Result<usize, BookError> {
    if let Some(missing) = required
        .iter()
        .find(|wanted| !slots.iter().any(|slot| slot.slot_type == **wanted))
    {
        return Err(BookError::IncompleteEvidence(
            format!("The container has no {missing:?} slot.").to_lowercase(),
        ));
    }
    Ok(slots
        .iter()
        .filter(|slot| slot.qualification.is_qualified())
        .count())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contracts::Outcome;

    #[test]
    fn a_missing_required_slot_is_named() {
        let slot = Slot {
            slot_type: SlotType::Recipient,
            owner_ref: "u".into(),
            edition: 1,
            qualification: Outcome::Qualified("keyref:x".into()),
        };
        assert_eq!(
            check(std::slice::from_ref(&slot), &[SlotType::Recipient]).unwrap(),
            1
        );
        assert!(check(&[slot], &[SlotType::Recovery])
            .unwrap_err()
            .message()
            .contains("recovery"));
    }
}

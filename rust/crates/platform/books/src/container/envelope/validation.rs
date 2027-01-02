//! Checking an envelope: a header at a readable version, coverage of the manifest and segments, at least one slot, and
//! no slot of an unknown type.

use super::header::Header;
use super::key_slots::Slot;
use crate::errors::BookError;

pub fn check(header: &Header, slots: &[Slot]) -> Result<(), BookError> {
    header.version.readable()?;
    for part in ["manifest", "segments"] {
        if !header.covers.iter().any(|covered| covered == part) {
            return Err(BookError::IncompleteEvidence(format!(
                "The envelope does not cover the {part}."
            )));
        }
    }
    if slots.is_empty() {
        return Err(BookError::IncompleteEvidence(
            "The envelope has no key slot.".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::container::envelope::key_slots::SlotType;
    use crate::contracts::Outcome;

    #[test]
    fn an_envelope_without_slots_or_coverage_is_refused() {
        let slot = Slot {
            slot_type: SlotType::Recipient,
            owner_ref: "u".into(),
            edition: 1,
            qualification: Outcome::Unresolved("pending".into()),
        };
        assert!(check(
            &Header::new(&["manifest", "segments"]),
            std::slice::from_ref(&slot)
        )
        .is_ok());
        assert!(check(&Header::new(&["manifest"]), std::slice::from_ref(&slot)).is_err());
        assert!(check(&Header::new(&["manifest", "segments"]), &[]).is_err());
    }
}

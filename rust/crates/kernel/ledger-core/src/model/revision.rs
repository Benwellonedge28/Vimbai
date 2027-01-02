//! The editions an entry goes through: the draft's edits, the one posted edition, and any later correction, which is a new entry. An
//! edit never reaches a posted edition.

use crate::foundation::errors::LedgerError;
use crate::foundation::identifiers::EntryId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Revision {
    Draft { edit: u32 },
    Posted,
    CorrectedBy(EntryId),
}

impl Revision {
    /// The revision after an edit: drafts move on; posted entries refuse.
    pub fn edited(&self) -> Result<Self, LedgerError> {
        match self {
            Self::Draft { edit } => Ok(Self::Draft { edit: edit + 1 }),
            _ => Err(LedgerError::DuplicateEntry {
                entry: "a posted entry is not edited".to_owned(),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_draft_can_be_edited_and_a_posted_or_corrected_entry_cannot() {
        assert_eq!(
            Revision::Draft { edit: 1 }.edited(),
            Ok(Revision::Draft { edit: 2 })
        );
        assert!(Revision::Posted.edited().is_err());
        assert!(Revision::CorrectedBy(EntryId::new("e-2").unwrap())
            .edited()
            .is_err());
    }
}

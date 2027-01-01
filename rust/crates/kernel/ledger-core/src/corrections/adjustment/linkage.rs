//! An adjustment names its original by identity and the revision it adjusts, never by a label such as "March rent".

use crate::foundation::errors::LedgerError;
use crate::foundation::identifiers::EntryId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdjustmentLink {
    pub original: EntryId,
    pub revision: u32,
}

pub fn link(
    original: Option<EntryId>,
    revision: Option<u32>,
) -> Result<AdjustmentLink, LedgerError> {
    match (original, revision) {
        (Some(original), Some(revision)) => Ok(AdjustmentLink { original, revision }),
        _ => Err(LedgerError::Unreadable {
            what: "the entry and revision an adjustment adjusts",
            said: String::new(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_adjustment_without_the_original_revision_is_not_linked() {
        assert!(link(Some(EntryId::new("e1").unwrap()), Some(1)).is_ok());
        assert!(link(Some(EntryId::new("e1").unwrap()), None).is_err());
        assert!(link(None, Some(1)).is_err());
    }
}

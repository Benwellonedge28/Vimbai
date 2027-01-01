//! A correction keeps three identities apart: the original, the correction proposed, and the successor a store confirmed. A proposal
//! with no confirmation leaves the successor absent.

use crate::foundation::identifiers::EntryId;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Relation {
    Reverses,
    Adjusts,
    Reclassifies,
    Restates,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CorrectionRef {
    pub original: EntryId,
    pub proposed: EntryId,
    pub relation: Relation,
    pub confirmed_successor: Option<EntryId>,
}

impl CorrectionRef {
    pub fn confirm(&mut self, receipt_entry: EntryId) {
        self.confirmed_successor = Some(receipt_entry);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_proposed_correction_has_no_successor_until_confirmed() {
        let id = |text: &str| EntryId::new(text).unwrap();
        let mut fix = CorrectionRef {
            original: id("J1"),
            proposed: id("C1"),
            relation: Relation::Adjusts,
            confirmed_successor: None,
        };
        assert_eq!(fix.original, id("J1"));
        assert_eq!(fix.confirmed_successor, None);
        fix.confirm(id("C1"));
        assert_eq!(fix.confirmed_successor, Some(id("C1")));
    }
}

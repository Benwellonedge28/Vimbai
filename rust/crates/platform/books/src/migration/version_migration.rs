//! Moving to a new version of a Book's type. When a new Company Book succeeds an old one, the link records the
//! succession; none of the old Book's debts come with it.

use crate::errors::BookError;
use crate::foundation::identity::BookId;
use crate::relationships::evidence::{record, RelationEvidence};
use crate::relationships::relation::propose;
use crate::relationships::relation_type::RelationType;

pub fn succeed(old: &BookId, new: &BookId, by: &str) -> Result<RelationEvidence, BookError> {
    Ok(record(
        propose(old, new, RelationType::PredecessorSuccessor)?,
        by,
        None,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_successor_takes_no_debts() {
        let evidence = succeed(
            &BookId::parse("trader").unwrap(),
            &BookId::parse("company").unwrap(),
            "rudo",
        )
        .unwrap();
        assert!(!evidence.transfers_liabilities);
    }
}

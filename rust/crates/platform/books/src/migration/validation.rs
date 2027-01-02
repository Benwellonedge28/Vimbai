//! Validating a migration: matching totals are not enough if the owner map disagrees anywhere.

use super::reconciliation::{reconcile, Reconciled};
use super::SourceBook;
use crate::errors::BookError;

pub fn validate(source: &[SourceBook], target: &[SourceBook]) -> Result<(), BookError> {
    match reconcile(source, target) {
        Reconciled::Matched => Ok(()),
        Reconciled::Blocked { wrong } => Err(BookError::Conflict(format!(
            "{} Book(s) do not match their owners.",
            wrong.len().max(1)
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matching_totals_with_a_bad_owner_map_are_invalid() {
        let book = |id: &str, owner: &str| SourceBook {
            id: id.into(),
            owner: owner.into(),
            type_or_tier: "household".into(),
        };
        assert!(validate(&[book("a", "rudo")], &[book("a", "tariro")]).is_err());
        assert!(validate(&[book("a", "rudo")], &[book("a", "rudo")]).is_ok());
    }
}

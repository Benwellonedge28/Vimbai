//! The part of a Book's history a validation read: up to which position, and whether every entry up to it was read. A validation asked
//! about a later point, or over a partial read, does not stand.

use crate::foundation::errors::LedgerError;
use crate::foundation::scope::LedgerScope;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistorySnapshot {
    pub scope: LedgerScope,
    pub through: u64,
    pub complete: bool,
}

pub fn covers(
    snapshot: &HistorySnapshot,
    scope: &LedgerScope,
    through: u64,
) -> Result<(), LedgerError> {
    snapshot.scope.require(scope)?;
    if snapshot.through != through || !snapshot.complete {
        return Err(LedgerError::IncomparableCut);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::scope;

    #[test]
    fn a_partial_read_or_another_point_does_not_cover_the_validation() {
        let read = HistorySnapshot {
            scope: scope("b"),
            through: 40,
            complete: true,
        };
        assert!(covers(&read, &scope("b"), 40).is_ok());
        assert!(covers(&read, &scope("b"), 41).is_err());
        assert!(covers(
            &HistorySnapshot {
                complete: false,
                ..read
            },
            &scope("b"),
            40
        )
        .is_err());
    }
}

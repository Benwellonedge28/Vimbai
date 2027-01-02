//! The accounting policy a Book follows: which reporting standard and method, at which edition. An outcome that depends
//! on it is qualified only once the amounts, currency, method, scope and source it used are pinned.

use super::{Category, PolicyRecord};
use crate::contracts::Binding;
use crate::errors::BookError;

/// What an accounting outcome was worked out from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pinned {
    pub currency: Option<String>,
    pub method: Option<String>,
    pub scope: Option<String>,
    pub source_snapshot: Option<String>,
}

/// Whether an outcome may be called qualified under this policy.
pub fn qualify(record: &PolicyRecord, asked: &Binding, pinned: &Pinned) -> Result<(), BookError> {
    if record.category != Category::Accounting || !record.in_effect(asked) {
        return Err(BookError::IncompleteEvidence(
            "No accounting policy is in effect for this Book.".into(),
        ));
    }
    let missing: Vec<&str> = [
        ("currency", pinned.currency.is_none()),
        ("method", pinned.method.is_none()),
        ("scope", pinned.scope.is_none()),
        ("source", pinned.source_snapshot.is_none()),
    ]
    .into_iter()
    .filter_map(|(name, absent)| absent.then_some(name))
    .collect();
    if missing.is_empty() {
        Ok(())
    } else {
        Err(BookError::IncompleteEvidence(format!(
            "Not pinned: {}.",
            missing.join(", ")
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contracts::Stage;
    use crate::policies::record;

    #[test]
    fn an_outcome_needs_every_input_pinned() {
        let applied = record(Category::Accounting, Stage::Applied, true);
        let all = Pinned {
            currency: Some("USD".into()),
            method: Some("accrual".into()),
            scope: Some("book".into()),
            source_snapshot: Some("s1".into()),
        };
        assert!(qualify(&applied, &applied.binding, &all).is_ok());
        let error = qualify(
            &applied,
            &applied.binding,
            &Pinned {
                method: None,
                ..all.clone()
            },
        )
        .unwrap_err();
        assert_eq!(error.message(), "Not pinned: method.");
        let planned = record(Category::Accounting, Stage::Planned, true);
        assert!(qualify(&planned, &planned.binding, &all).is_err());
    }
}

//! A draft may be incomplete: no day yet, lines that do not yet balance. It stays a draft; it is never posted or reported as a figure
//! until every rule passes.

use crate::foundation::errors::LedgerError;
use crate::model::entry::Entry;

#[derive(Debug, PartialEq, Eq)]
pub enum DraftState {
    ReadyToPost,
    StillDraft(Vec<LedgerError>),
}

/// One rule an entry must pass before it may be posted.
pub type Rule = fn(&Entry) -> Result<(), LedgerError>;

pub fn draft_state(entry: &Entry, checks: &[Rule]) -> DraftState {
    let open: Vec<LedgerError> = checks
        .iter()
        .filter_map(|check| check(entry).err())
        .collect();
    if open.is_empty() {
        DraftState::ReadyToPost
    } else {
        DraftState::StillDraft(open)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::invariants::double_entry::check_double_entry;
    use crate::tests::{entry, line};

    #[test]
    fn an_unbalanced_draft_stays_a_draft_and_says_why() {
        let checks: [Rule; 1] = [check_double_entry];
        let half = entry(
            "b",
            "e",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "4")],
        );
        assert!(
            matches!(draft_state(&half, &checks), DraftState::StillDraft(open) if open.len() == 1)
        );
        let whole = entry(
            "b",
            "e",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        assert_eq!(draft_state(&whole, &checks), DraftState::ReadyToPost);
    }
}

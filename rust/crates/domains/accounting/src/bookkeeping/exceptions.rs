//! Bookkeeping exceptions: typed blockers, kept per work item with the next actions allowed. Resolving one never quietly
//! reinterprets an intent already submitted. A missing receipt and a mismatched one are two blockers.

#[derive(Debug, PartialEq, Eq)]
pub enum Blocker {
    MissingReceipt,
    MismatchedReceipt { expected: String, found: String },
    MissingCurrency,
}

pub fn next_actions(blocker: &Blocker) -> &'static [&'static str] {
    match blocker {
        Blocker::MissingReceipt => &["attach receipt", "mark as not required with approval"],
        Blocker::MismatchedReceipt { .. } => &["replace receipt", "explain difference"],
        Blocker::MissingCurrency => &["set currency"],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_blocker_has_its_own_actions() {
        assert_ne!(
            next_actions(&Blocker::MissingReceipt),
            next_actions(&Blocker::MismatchedReceipt {
                expected: "r1".into(),
                found: "r2".into()
            })
        );
    }
}

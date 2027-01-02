//! Completing a close: only once the exact prerequisite cut, an accepted close action and the reconciliation of
//! outstanding intents all line up.

pub fn complete(
    prerequisite_cut: &str,
    close_cut: &str,
    close_accepted: bool,
    intents_reconciled: bool,
) -> bool {
    prerequisite_cut == close_cut && close_accepted && intents_reconciled
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_must_line_up() {
        assert!(complete("2027-01-31", "2027-01-31", true, true));
        assert!(!complete("2027-01-31", "2027-01-31", true, false));
    }
}

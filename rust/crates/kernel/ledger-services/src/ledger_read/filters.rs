//! What a ledger read is narrowed to by the caller, and what the read actually covered, kept apart. The caller's permissions are not
//! a filter and are never relaxed by one.

use crate::ledger_read::ledger_window::Window;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selection {
    pub accounts: Vec<String>,
    pub window: Window,
    pub currency: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observed {
    pub requested: Selection,
    pub covered: Selection,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_narrower_read_keeps_what_was_asked_beside_what_was_covered() {
        let asked = Selection {
            accounts: vec!["A".into()],
            window: Window::days("2026-01-01", "2026-03-31"),
            currency: None,
        };
        let covered = Selection {
            window: Window::days("2026-01-01", "2026-02-28"),
            ..asked.clone()
        };
        let observed = Observed {
            requested: asked,
            covered,
        };
        assert_ne!(observed.requested.window, observed.covered.window);
    }
}

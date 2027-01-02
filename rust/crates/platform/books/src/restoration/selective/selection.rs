//! The components chosen for a selective restore, each with the snapshot it comes from. Components not listed are not
//! included by default.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selected {
    pub component: String,
    pub snapshot: String,
}

pub fn included(selection: &[Selected], component: &str) -> bool {
    selection.iter().any(|one| one.component == component)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unlisted_components_are_not_included() {
        let selection = [Selected {
            component: "documents".into(),
            snapshot: "s-1".into(),
        }];
        assert!(included(&selection, "documents"));
        assert!(!included(&selection, "ledger"));
    }
}

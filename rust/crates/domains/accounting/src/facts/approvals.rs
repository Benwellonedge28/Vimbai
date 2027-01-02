//! Approvals: an approval covers one revision of one thing, for one action, in one scope. Changing the content makes
//! the approval stale; approving and deciding the treatment are separate.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Approval {
    pub subject: String,
    pub revision: String,
    pub action: String,
    pub scope: String,
    pub by: String,
}

pub fn covers(
    approval: &Approval,
    subject: &str,
    revision: &str,
    action: &str,
    scope: &str,
) -> bool {
    approval.subject == subject
        && approval.revision == revision
        && approval.action == action
        && scope.starts_with(approval.scope.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_revision_needs_a_new_approval() {
        let approval = Approval {
            subject: "d1".into(),
            revision: "r1".into(),
            action: "post".into(),
            scope: "book-b".into(),
            by: "u".into(),
        };
        assert!(covers(&approval, "d1", "r1", "post", "book-b/x"));
        assert!(!covers(&approval, "d1", "r2", "post", "book-b"));
        assert!(!covers(&approval, "d1", "r1", "reverse", "book-b"));
    }
}

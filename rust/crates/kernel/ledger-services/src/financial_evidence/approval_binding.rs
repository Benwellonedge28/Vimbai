//! An approval as evidence: of which action on which revision. It approves nothing later.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApprovalBinding {
    pub action: String,
    pub revision: u64,
    pub by: String,
}

impl ApprovalBinding {
    pub fn covers(&self, action: &str, revision: u64) -> bool {
        self.action == action && self.revision == revision
    }
}

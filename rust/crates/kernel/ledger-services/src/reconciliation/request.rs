//! A reconciliation asked for: the two sources by role, the days it covers (from inclusive, until exclusive), the editions read and
//! the matching allowed. Its key is made from all of these, so the same request always has the same key.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReconciliationRequest {
    pub left: String,
    pub right: String,
    pub from: String,
    pub until: String,
    pub editions: (u64, u64),
    pub match_by_reference: bool,
}

impl ReconciliationRequest {
    pub fn key(&self) -> String {
        format!(
            "{}|{}|{}..{}|{}/{}|{}",
            self.left,
            self.right,
            self.from,
            self.until,
            self.editions.0,
            self.editions.1,
            self.match_by_reference
        )
    }
}

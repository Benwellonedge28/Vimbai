//! Pending work at close: unresolved submissions, provisional transactions and blocked work are shown separately, each
//! with its original identity.

#[derive(Debug, PartialEq, Eq)]
pub struct Pending {
    pub unresolved_submissions: Vec<String>,
    pub provisional: Vec<String>,
    pub blocked: Vec<String>,
}

impl Pending {
    pub fn clear(&self) -> bool {
        self.unresolved_submissions.is_empty()
            && self.provisional.is_empty()
            && self.blocked.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any_pending_item_holds_the_close() {
        let pending = Pending {
            unresolved_submissions: vec!["op-5".into()],
            provisional: vec![],
            blocked: vec![],
        };
        assert!(!pending.clear());
    }
}

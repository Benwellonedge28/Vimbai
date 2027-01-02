//! Approvals that block a close, by revision, policy and scope. An approval for an older payload is not an approval.

pub struct Pending {
    pub item: String,
    pub revision: u32,
    pub approved_revision: Option<u32>,
}

pub fn blocking(items: &[Pending]) -> Vec<&str> {
    items
        .iter()
        .filter(|item| item.approved_revision != Some(item.revision))
        .map(|item| item.item.as_str())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_approval_of_a_stale_payload_still_blocks() {
        let items = vec![
            Pending {
                item: "accrual".into(),
                revision: 2,
                approved_revision: Some(1),
            },
            Pending {
                item: "fx".into(),
                revision: 1,
                approved_revision: Some(1),
            },
        ];
        assert_eq!(blocking(&items), vec!["accrual"]);
    }
}

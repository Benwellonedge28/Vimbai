//! Statement items: used with their provenance and acceptance revision. A feed's status or a display reference alone does
//! not prove which settlement an item is.

pub struct StatementItem {
    pub id: String,
    pub source: String,
    pub accepted_revision: Option<u32>,
    pub feed_status: String,
}

pub fn usable(item: &StatementItem) -> bool {
    item.accepted_revision.is_some() && !item.source.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_feed_status_is_not_acceptance() {
        let item = StatementItem {
            id: "s1".into(),
            source: "bank-export-jan".into(),
            accepted_revision: None,
            feed_status: "settled".into(),
        };
        assert!(!usable(&item));
        assert!(usable(&StatementItem {
            accepted_revision: Some(1),
            ..item
        }));
    }
}

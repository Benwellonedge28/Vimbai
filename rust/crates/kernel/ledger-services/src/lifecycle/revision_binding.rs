//! An approval holds for the revision it was given on. Content changed since needs approving again.

use crate::lifecycle::document_revision::DocumentRevision;

pub fn still_holds(approved: &DocumentRevision, now: &DocumentRevision) -> bool {
    approved.digest == now.digest
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn an_approval_lapses_when_the_content_changes() {
        let approved = DocumentRevision::of(2, &json!({"total": "100"}));
        assert!(still_holds(
            &approved,
            &DocumentRevision::of(3, &json!({"total": "100"}))
        ));
        assert!(!still_holds(
            &approved,
            &DocumentRevision::of(3, &json!({"total": "101"}))
        ));
    }
}

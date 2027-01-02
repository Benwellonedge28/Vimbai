//! Asking for a Book to pass to a new owner. The request records who asked, for which Book and to whom; Tenancy decides.
//! Until then nothing changes, and a decided succession still carries no balances or grants by itself.

use crate::contracts::Stage;
use crate::foundation::identity::BookId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SuccessionRequest {
    pub book: BookId,
    pub requested_by: String,
    pub to_owner: String,
    pub stage: Stage,
}

/// Whether the owner has changed: only once Tenancy applied the request.
pub fn owner_changed(request: &SuccessionRequest, tenancy_applied: bool) -> bool {
    tenancy_applied && request.stage == Stage::Applied
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_changes_nothing_until_tenancy_applies_it() {
        let request = SuccessionRequest {
            book: BookId::parse("b").unwrap(),
            requested_by: "rudo".into(),
            to_owner: "tariro".into(),
            stage: Stage::Planned,
        };
        assert!(!owner_changed(&request, false));
        assert!(!owner_changed(&request, true));
        assert!(owner_changed(
            &SuccessionRequest {
                stage: Stage::Applied,
                ..request
            },
            true
        ));
    }
}

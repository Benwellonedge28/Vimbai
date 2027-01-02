//! Deactivating an account stops new postings from the stated date. Past entries stay, and an authorised correction linked
//! to an earlier entry can still be posted.

pub fn may_post(
    deactivated_from: Option<&str>,
    posting_date: &str,
    linked_correction: bool,
) -> bool {
    match deactivated_from {
        Some(from) if posting_date >= from => linked_correction,
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corrections_still_reach_a_deactivated_account() {
        assert!(may_post(Some("2027-02-01"), "2027-01-31", false));
        assert!(!may_post(Some("2027-02-01"), "2027-02-01", false));
        assert!(may_post(Some("2027-02-01"), "2027-02-05", true));
    }
}

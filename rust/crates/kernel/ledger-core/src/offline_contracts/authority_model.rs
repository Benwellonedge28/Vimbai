//! Three things about work done offline are kept apart: the device was allowed to record it, the server agrees now, and the server
//! committed it. Only the last makes it part of the ledger.

#[derive(Debug, PartialEq, Eq)]
pub enum OfflineStanding {
    RecordedLocally,
    AcceptedNotCommitted,
    Committed,
}

pub fn standing(
    allowed_offline: bool,
    server_agrees: bool,
    receipt: Option<&str>,
) -> Option<OfflineStanding> {
    match (allowed_offline, server_agrees, receipt) {
        (_, _, Some(_)) => Some(OfflineStanding::Committed),
        (true, true, None) => Some(OfflineStanding::AcceptedNotCommitted),
        (true, false, None) => Some(OfflineStanding::RecordedLocally),
        (false, _, None) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn permission_to_record_offline_is_not_a_commit() {
        assert_eq!(
            standing(true, false, None),
            Some(OfflineStanding::RecordedLocally)
        );
        assert_eq!(
            standing(true, true, None),
            Some(OfflineStanding::AcceptedNotCommitted)
        );
        assert_eq!(
            standing(true, true, Some("r")),
            Some(OfflineStanding::Committed)
        );
        assert_eq!(standing(false, false, None), None);
    }
}

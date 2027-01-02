//! Revoking a key. The current revocation answer decides; a member having received a package before keeps the record
//! of that, but it does not override the revocation.

pub fn may_open(revoked_now: bool, _received_before: bool) -> bool {
    !revoked_now
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_earlier_receipt_does_not_override_revocation() {
        assert!(!may_open(true, true));
        assert!(may_open(false, true));
    }
}

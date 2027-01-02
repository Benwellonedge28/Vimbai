//! Reading older backups. After checking which members have been removed since, only supported, scoped reads of the
//! history are allowed.

pub fn may_read(supported_version: bool, in_scope: bool, reader_still_member: bool) -> bool {
    supported_version && in_scope && reader_still_member
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_removed_member_cannot_read_an_old_backup() {
        assert!(may_read(true, true, true));
        assert!(!may_read(true, true, false));
        assert!(!may_read(false, true, true));
    }
}

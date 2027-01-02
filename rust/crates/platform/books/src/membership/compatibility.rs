//! Reading memberships older apps wrote. The read they already use keeps working; it is never a way into a protected
//! change, which goes through current Access Control like any other.

/// Whether an older membership record may be used for an operation.
pub fn legacy_record_serves(protected_operation: bool) -> bool {
    !protected_operation
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_older_record_reads_but_does_not_authorise() {
        assert!(legacy_record_serves(false));
        assert!(!legacy_record_serves(true));
    }
}

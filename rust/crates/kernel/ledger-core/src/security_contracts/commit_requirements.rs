//! A protected write needs two things, held apart: the authority to make it, and the store's confirmation that it was made. Either alone
//! is not a committed, permitted write.

#[derive(Debug, PartialEq, Eq)]
pub enum WriteStanding {
    PermittedAndCommitted,
    PermittedNotCommitted,
    CommittedWithoutAuthority,
    Neither,
}

pub fn write_standing(authority: Option<&str>, receipt: Option<&str>) -> WriteStanding {
    match (authority, receipt) {
        (Some(_), Some(_)) => WriteStanding::PermittedAndCommitted,
        (Some(_), None) => WriteStanding::PermittedNotCommitted,
        (None, Some(_)) => WriteStanding::CommittedWithoutAuthority,
        (None, None) => WriteStanding::Neither,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_receipt_without_authority_is_named_and_not_passed() {
        assert_eq!(
            write_standing(Some("d-1"), Some("r-1")),
            WriteStanding::PermittedAndCommitted
        );
        assert_eq!(
            write_standing(None, Some("r-1")),
            WriteStanding::CommittedWithoutAuthority
        );
        assert_eq!(
            write_standing(Some("d-1"), None),
            WriteStanding::PermittedNotCommitted
        );
    }
}

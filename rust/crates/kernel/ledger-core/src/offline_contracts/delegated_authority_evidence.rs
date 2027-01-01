//! A device may act for the owner only within what it was granted: the Book, the kind of operation, the edition of the grant and how long
//! it lasts. On reconnecting, the grant is checked again before anything done offline is accepted.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Delegation {
    pub book: String,
    pub operation: String,
    pub edition: u32,
    pub valid_until: u64,
}

pub fn still_covers(
    grant: &Delegation,
    book: &str,
    operation: &str,
    current_edition: u32,
    at: u64,
) -> bool {
    grant.book == book
        && grant.operation == operation
        && grant.edition == current_edition
        && at <= grant.valid_until
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_grant_revised_while_offline_no_longer_covers_the_work() {
        let grant = Delegation {
            book: "b".into(),
            operation: "sale".into(),
            edition: 1,
            valid_until: 100,
        };
        assert!(still_covers(&grant, "b", "sale", 1, 90));
        assert!(!still_covers(&grant, "b", "sale", 2, 90));
        assert!(!still_covers(&grant, "b", "sale", 1, 101));
        assert!(!still_covers(&grant, "b", "refund", 1, 90));
    }
}

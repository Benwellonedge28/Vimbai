//! The reporting entity: the entity and its consolidation scope come from approved scope evidence, membership history is
//! kept, and separate source ledgers are never merged into one.

pub struct Membership {
    pub member: String,
    pub ledger: String,
    pub from: String,
}

/// The ledgers a report reads, each kept as its own source.
pub fn ledgers_for<'a>(members: &'a [Membership], on: &str) -> Vec<&'a str> {
    let mut ledgers: Vec<&str> = members
        .iter()
        .filter(|membership| membership.from.as_str() <= on)
        .map(|membership| membership.ledger.as_str())
        .collect();
    ledgers.sort();
    ledgers.dedup();
    ledgers
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn members_keep_their_own_ledgers() {
        let members = vec![
            Membership {
                member: "a".into(),
                ledger: "ledger-a".into(),
                from: "2026-01-01".into(),
            },
            Membership {
                member: "b".into(),
                ledger: "ledger-b".into(),
                from: "2027-06-01".into(),
            },
        ];
        assert_eq!(ledgers_for(&members, "2027-01-31"), vec!["ledger-a"]);
        assert_eq!(
            ledgers_for(&members, "2027-12-31"),
            vec!["ledger-a", "ledger-b"]
        );
    }
}

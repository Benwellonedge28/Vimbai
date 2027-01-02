//! Related parties: who is related, and from when to when, comes from relationship evidence, never from a counterparty's
//! display name on a transaction.

pub struct Relationship {
    pub party_id: String,
    pub from: String,
    pub until: Option<String>,
}

pub fn related(relationships: &[Relationship], party_id: &str, on: &str) -> bool {
    relationships.iter().any(|relationship| {
        relationship.party_id == party_id
            && relationship.from.as_str() <= on
            && relationship.until.as_deref().is_none_or(|until| on < until)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_matching_name_is_not_a_relationship() {
        let relationships = vec![Relationship {
            party_id: "party-42".into(),
            from: "2026-03-01".into(),
            until: None,
        }];
        assert!(related(&relationships, "party-42", "2027-01-31"));
        assert!(!related(&relationships, "party-43", "2027-01-31"));
        assert!(!related(&relationships, "party-42", "2026-01-31"));
    }
}

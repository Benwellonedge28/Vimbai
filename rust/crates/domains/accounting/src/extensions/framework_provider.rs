//! A framework provider answers which requirements apply to a scope on a date, with the edition they come from. It
//! cannot change the order of authority: a regulator's rule still comes before a framework's.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Requirement {
    pub id: String,
    pub edition: String,
    pub authority_rank: u32,
    pub effective_from: String,
}

/// The requirements in force on a date, ordered by the authority rank Accounting holds, not the provider's order.
pub fn in_force<'a>(requirements: &'a [Requirement], on: &str) -> Vec<&'a Requirement> {
    let mut found: Vec<&Requirement> = requirements
        .iter()
        .filter(|requirement| requirement.effective_from.as_str() <= on)
        .collect();
    found.sort_by_key(|requirement| requirement.authority_rank);
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authority_order_is_kept() {
        let requirements = vec![
            Requirement {
                id: "framework".into(),
                edition: "2026".into(),
                authority_rank: 3,
                effective_from: "2026-01-01".into(),
            },
            Requirement {
                id: "statute".into(),
                edition: "act-9".into(),
                authority_rank: 1,
                effective_from: "2025-01-01".into(),
            },
            Requirement {
                id: "future".into(),
                edition: "2028".into(),
                authority_rank: 2,
                effective_from: "2028-01-01".into(),
            },
        ];
        let ids: Vec<&str> = in_force(&requirements, "2027-01-02")
            .iter()
            .map(|requirement| requirement.id.as_str())
            .collect();
        assert_eq!(ids, vec!["statute", "framework"]);
    }
}

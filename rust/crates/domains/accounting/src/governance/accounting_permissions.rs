//! Accounting permissions: consumes the current authoritative grant for a scoped action. No role is issued here, and two
//! grants that share a display label stay distinct by the operation revision they cover.

pub struct Grant<'a> {
    pub actor: &'a str,
    pub operation: &'a str,
    pub revision: u32,
    pub decision: Option<&'a str>,
}

pub fn permitted(grants: &[Grant], actor: &str, operation: &str, revision: u32) -> bool {
    grants.iter().any(|grant| {
        grant.actor == actor
            && grant.operation == operation
            && grant.revision == revision
            && grant.decision.is_some()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_grant_without_a_decision_permits_nothing() {
        let grants = [
            Grant {
                actor: "a1",
                operation: "post",
                revision: 2,
                decision: None,
            },
            Grant {
                actor: "a1",
                operation: "post",
                revision: 3,
                decision: Some("d-9"),
            },
        ];
        assert!(!permitted(&grants, "a1", "post", 2));
        assert!(permitted(&grants, "a1", "post", 3));
    }
}

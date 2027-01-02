//! A reference to a Book's ownership: the owner's current role, the scope, the edition of the decision and the dates it
//! holds for. Attaching a Book to something else does not change any of these.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnershipReference {
    pub owner: String,
    pub role: String,
    pub scope: String,
    pub decision_edition: u32,
    pub from: String,
    pub until: Option<String>,
}

/// Whether the reference holds on `day`.
pub fn holds_on(reference: &OwnershipReference, day: &str) -> bool {
    reference.from.as_str() <= day && reference.until.as_deref().is_none_or(|until| day <= until)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reference_holds_only_for_its_dates() {
        let reference = OwnershipReference {
            owner: "rudo".into(),
            role: "owner".into(),
            scope: "book".into(),
            decision_edition: 2,
            from: "2026-01-01".into(),
            until: Some("2026-12-31".into()),
        };
        assert!(holds_on(&reference, "2026-06-30"));
        assert!(!holds_on(&reference, "2027-01-02"));
    }
}

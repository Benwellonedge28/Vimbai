//! What a validation can say, each on its own: the arithmetic balances, the evidence for it is complete, the entry is allowed,
//! it was submitted, it was committed. A response proves only the checks it names.

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ValidationResponse {
    pub balances: bool,
    pub evidence_complete: bool,
    /// Never decided here: whoever owns the policy says.
    pub allowed: Option<bool>,
    pub submitted: bool,
    pub committed: bool,
    pub problems: Vec<String>,
}

impl ValidationResponse {
    /// The checks this response speaks to, by name.
    pub fn checked(&self) -> Vec<&'static str> {
        let mut named = vec!["arithmetic"];
        if self.evidence_complete {
            named.push("evidence");
        }
        named
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_balanced_entry_is_not_therefore_committed() {
        let response = ValidationResponse {
            balances: true,
            ..ValidationResponse::default()
        };
        assert!(!response.committed && !response.submitted);
        assert_eq!(response.allowed, None);
        assert_eq!(response.checked(), vec!["arithmetic"]);
    }
}

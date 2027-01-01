//! An approval is for one exact edition of what was approved. After an amendment the old approval still stands in the record, but it
//! does not approve the amended edition.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditionApproval {
    pub decision: String,
    pub operation: String,
    pub edition: u32,
}

pub fn approves_edition(approval: &EditionApproval, operation: &str, edition: u32) -> bool {
    approval.operation == operation && approval.edition == edition
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_approval_of_edition_one_does_not_approve_edition_two() {
        let yes = EditionApproval {
            decision: "d-1".into(),
            operation: "op".into(),
            edition: 1,
        };
        assert!(approves_edition(&yes, "op", 1));
        assert!(!approves_edition(&yes, "op", 2));
    }
}

//! Grant conditions: each carries the owner's status and cutoff, and is satisfied, waived or unresolved. A condition with
//! only a notification stays pending.

#[derive(Debug, PartialEq, Eq)]
pub enum Condition {
    Satisfied,
    Waived,
    Unresolved,
}

pub fn status(reviewed_evidence: bool, waiver: bool, _notification_only: bool) -> Condition {
    match (reviewed_evidence, waiver) {
        (_, true) => Condition::Waived,
        (true, false) => Condition::Satisfied,
        (false, false) => Condition::Unresolved,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_notification_is_not_satisfaction() {
        assert_eq!(status(true, false, false), Condition::Satisfied);
        assert_eq!(status(false, false, true), Condition::Unresolved);
    }
}

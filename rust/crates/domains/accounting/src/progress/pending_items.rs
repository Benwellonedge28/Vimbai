//! Pending items as progress: a missing record, an approval still pending, an ambiguous submission and a mismatch each get
//! their own row and their own next action.

#[derive(Debug, PartialEq, Eq)]
pub enum Pending {
    MissingRecord,
    AwaitingApproval,
    AmbiguousSubmission,
    Mismatch,
}

pub fn next_action(item: &Pending) -> &'static str {
    match item {
        Pending::MissingRecord => "supply the record",
        Pending::AwaitingApproval => "approve or reject",
        Pending::AmbiguousSubmission => "look up the original operation",
        Pending::Mismatch => "investigate the difference",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_has_its_own_next_step() {
        assert_eq!(
            next_action(&Pending::AmbiguousSubmission),
            "look up the original operation"
        );
        assert_ne!(
            next_action(&Pending::MissingRecord),
            next_action(&Pending::Mismatch)
        );
    }
}

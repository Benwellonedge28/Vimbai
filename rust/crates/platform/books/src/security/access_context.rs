//! The context of a request: which Book and which kind of record, exactly. The access decision comes back separately
//! and is stored beside it, not merged into it.

use crate::contracts::Outcome;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccessContext {
    pub book: String,
    pub record_kind: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decided {
    pub context: AccessContext,
    pub decision: Outcome<bool>,
}

pub fn allowed(decided: &Decided, book: &str, record_kind: &str) -> bool {
    decided.context.book == book
        && decided.context.record_kind == record_kind
        && decided.decision.qualified() == Some(&true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_decision_covers_only_its_own_context() {
        let decided = Decided {
            context: AccessContext {
                book: "b".into(),
                record_kind: "invoice".into(),
            },
            decision: Outcome::Qualified(true),
        };
        assert!(allowed(&decided, "b", "invoice"));
        assert!(!allowed(&decided, "b", "payroll"));
    }
}

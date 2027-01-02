//! Why two rows were matched: their ids and editions, the fields compared and the rule that decided.

use crate::reconciliation::matching::candidate::Row;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchEvidence {
    pub left: (String, u64),
    pub right: (String, u64),
    pub compared: Vec<&'static str>,
    pub rule: &'static str,
}

impl MatchEvidence {
    pub fn of(left: &Row, right: &Row, compared: Vec<&'static str>, rule: &'static str) -> Self {
        Self {
            left: (left.id.clone(), left.edition),
            right: (right.id.clone(), right.edition),
            compared,
            rule,
        }
    }
}

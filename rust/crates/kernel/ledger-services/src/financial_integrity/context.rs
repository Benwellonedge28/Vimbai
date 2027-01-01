//! Whose records are checked, as of when, and under which edition of the rules. The time and the rules are separate facts.

use crate::foundation::ServiceScope;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntegrityContext {
    pub scope: ServiceScope,
    pub as_of: String,
    pub rule_edition: u64,
}

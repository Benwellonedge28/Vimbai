//! What a restore is expected to be: the cut, and what must hold before anyone may switch to it.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoveryContext {
    pub cut: u64,
    pub must_match: Vec<&'static str>,
}

impl Default for RecoveryContext {
    fn default() -> Self {
        Self {
            cut: 0,
            must_match: vec!["entries", "accounts", "balances", "history"],
        }
    }
}

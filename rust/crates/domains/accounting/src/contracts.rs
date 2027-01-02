//! The Accounting contracts other services call: Accounting owns recognition and the journal intent, Ledger Core validates
//! and Ledger Services gives the durable receipt. Acknowledging a command or answering a query never makes a figure
//! posted. When an intent is accepted and the posting reply is lost, a lookup by the original operation finds the same
//! receipt once, or says it is unresolved; no new intent is made.

pub mod commands;
pub mod compatibility;
pub mod events;
pub mod posting_intent;
pub mod posting_receipt;
pub mod queries;
pub mod report_snapshot;

/// Why a contract call did not give an answer. Unavailable and denied are never confused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    Unavailable,
    Denied(String),
    Unsupported { version: u32 },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unavailable_is_not_denied() {
        assert_ne!(Refusal::Unavailable, Refusal::Denied("scope".into()));
    }
}

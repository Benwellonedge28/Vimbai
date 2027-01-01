//! The server's refusal of offline work is tied to that work's exact intent. A refusal never undoes something the server already
//! committed; if both are reported, the commit stands and the conflict is named.

use crate::transaction::outcome::Outcome;

#[derive(Debug, PartialEq, Eq)]
pub enum Settled {
    Refused,
    Committed,
    ConflictingReports,
}

pub fn settle(
    refused_intent: Option<&str>,
    committed_intent: Option<&str>,
    intent: &str,
) -> Option<Settled> {
    let refused = refused_intent == Some(intent);
    let committed = committed_intent == Some(intent);
    match (refused, committed) {
        (true, true) => Some(Settled::ConflictingReports),
        (true, false) => Some(Settled::Refused),
        (false, true) => Some(Settled::Committed),
        (false, false) => None,
    }
}

pub fn as_outcome(settled: &Settled, receipt: &str) -> Outcome {
    match settled {
        Settled::Refused => Outcome::Rejected {
            code: "offline.refused".into(),
        },
        Settled::Committed | Settled::ConflictingReports => Outcome::VerifiedCommitted {
            receipt: receipt.to_owned(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refusal_does_not_undo_a_commit() {
        assert_eq!(
            settle(Some("i1"), Some("i1"), "i1"),
            Some(Settled::ConflictingReports)
        );
        assert!(matches!(
            as_outcome(&Settled::ConflictingReports, "r"),
            Outcome::VerifiedCommitted { .. }
        ));
        assert_eq!(settle(Some("i2"), None, "i1"), None);
    }
}

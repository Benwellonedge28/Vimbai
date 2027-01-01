//! A refusal before anything was written is certain: the store says no and nothing changed. It is never confused with a lost answer after
//! something may have been written, which stays unknown.

use crate::foundation::errors::LedgerError;
use crate::transaction::outcome::Outcome;

#[derive(Debug, PartialEq, Eq)]
pub struct Rejection {
    pub reason: LedgerError,
    pub nothing_written: bool,
}

pub fn outcome_of(rejection: Option<&Rejection>, reply_lost: bool) -> Option<Outcome> {
    match (rejection, reply_lost) {
        (Some(one), _) if one.nothing_written => Some(Outcome::Rejected {
            code: one.reason.code().to_owned(),
        }),
        (_, true) => Some(Outcome::Unknown),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refusal_with_nothing_written_is_rejected_and_a_lost_reply_is_unknown() {
        let no = Rejection {
            reason: LedgerError::Unbalanced {
                currency: "USD".into(),
            },
            nothing_written: true,
        };
        assert_eq!(
            outcome_of(Some(&no), false),
            Some(Outcome::Rejected {
                code: "ledger.unbalanced".into()
            })
        );
        assert_eq!(outcome_of(None, true), Some(Outcome::Unknown));
        let unsure = Rejection {
            nothing_written: false,
            ..no
        };
        assert_eq!(outcome_of(Some(&unsure), true), Some(Outcome::Unknown));
    }
}

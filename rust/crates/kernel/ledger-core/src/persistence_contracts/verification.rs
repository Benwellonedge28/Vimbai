//! After an interrupted write, the store is read again. If the entry and the operation's result are both there, it committed; if neither
//! is, it did not; if only one is, or the read could not be made, the outcome stays unknown.

use crate::transaction::outcome::Outcome;

pub fn after_interruption(
    entry_read_back: Option<bool>,
    result_read_back: Option<bool>,
    receipt: &str,
) -> Outcome {
    match (entry_read_back, result_read_back) {
        (Some(true), Some(true)) => Outcome::VerifiedCommitted {
            receipt: receipt.to_owned(),
        },
        (Some(false), Some(false)) => Outcome::VerifiedNotApplied,
        _ => Outcome::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_a_write_or_no_read_leaves_the_outcome_unknown() {
        assert_eq!(
            after_interruption(Some(true), Some(true), "r"),
            Outcome::VerifiedCommitted {
                receipt: "r".into()
            }
        );
        assert_eq!(
            after_interruption(Some(false), Some(false), "r"),
            Outcome::VerifiedNotApplied
        );
        assert_eq!(
            after_interruption(Some(true), Some(false), "r"),
            Outcome::Unknown
        );
        assert_eq!(after_interruption(None, Some(true), "r"), Outcome::Unknown);
    }
}

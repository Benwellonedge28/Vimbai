//! Two reports about one request are put together: if they agree, that is the outcome; if one says committed and the other not applied,
//! they conflict and the conflict is reported. A commit is never inferred.

use crate::transaction::outcome::Outcome;

#[derive(Debug, PartialEq, Eq)]
pub enum Combined {
    Agreed(Outcome),
    Conflicting,
    Unknown,
}

pub fn combine(a: &Outcome, b: &Outcome) -> Combined {
    match (a, b) {
        (Outcome::Unknown, Outcome::Unknown) => Combined::Unknown,
        (Outcome::Unknown, known) | (known, Outcome::Unknown) => Combined::Agreed(known.clone()),
        (x, y) if x == y => Combined::Agreed(x.clone()),
        _ => Combined::Conflicting,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn committed_and_not_applied_conflict_and_nothing_is_inferred() {
        let done = Outcome::VerifiedCommitted {
            receipt: "r".into(),
        };
        assert_eq!(
            combine(&done, &Outcome::VerifiedNotApplied),
            Combined::Conflicting
        );
        assert_eq!(
            combine(&Outcome::Unknown, &Outcome::Unknown),
            Combined::Unknown
        );
        assert_eq!(combine(&Outcome::Unknown, &done), Combined::Agreed(done));
    }
}

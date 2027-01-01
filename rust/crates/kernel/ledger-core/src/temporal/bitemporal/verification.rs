//! A record's revisions form one unbroken line: each has the same id, the next revision number, and becomes known exactly where the one
//! before stopped being known. A gap or an overlap is refused.

use crate::foundation::errors::LedgerError;
use crate::temporal::bitemporal::model::Bitemporal;

pub fn verify_revisions<T>(revisions: &[Bitemporal<T>]) -> Result<(), LedgerError> {
    for pair in revisions.windows(2) {
        let (before, after) = (&pair[0], &pair[1]);
        let joined = before.known.until == Some(after.known.from);
        if before.id != after.id || after.revision != before.revision + 1 || !joined {
            return Err(LedgerError::ChainBroken {
                sequence: u64::from(after.revision),
                why: format!(
                    "revision {} of {} does not follow the one before",
                    after.revision, after.id
                ),
            });
        }
    }
    match revisions.last() {
        Some(last) if last.known.until.is_some() => Err(LedgerError::ChainBroken {
            sequence: u64::from(last.revision),
            why: "the last revision was replaced by one not given".to_owned(),
        }),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::temporal::revision_interval::Known;
    use crate::temporal::valid_interval::ValidInterval;
    use vimbai_common::temporal::CivilDate;

    fn revision(number: u32, from: u64, until: Option<u64>) -> Bitemporal<()> {
        let day = CivilDate::new(2027, 1, 1).unwrap();
        Bitemporal {
            id: "r".into(),
            valid: ValidInterval::new("gregorian", day, None).unwrap(),
            known: Known { from, until },
            revision: number,
            provenance: "p".into(),
            value: (),
        }
    }

    #[test]
    fn revisions_join_end_to_end_and_a_gap_is_refused() {
        assert!(verify_revisions(&[revision(1, 0, Some(5)), revision(2, 5, None)]).is_ok());
        assert!(verify_revisions(&[revision(1, 0, Some(5)), revision(2, 6, None)]).is_err());
        assert!(verify_revisions(&[revision(1, 0, Some(5)), revision(3, 5, None)]).is_err());
        assert!(verify_revisions(&[revision(1, 0, Some(5))]).is_err());
    }
}

//! A copied segment of history names the segment before it. It follows only if that is the segment held before it, for the same ledger.

use crate::foundation::errors::LedgerError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Segment {
    pub ledger: String,
    pub id: String,
    pub predecessor: Option<String>,
}

pub fn follows(segment: &Segment, before: Option<&Segment>) -> Result<(), LedgerError> {
    match (before, &segment.predecessor) {
        (None, None) => Ok(()),
        (Some(before), Some(named)) if before.ledger == segment.ledger && before.id == *named => {
            Ok(())
        }
        _ => Err(LedgerError::ChainBroken {
            sequence: 0,
            why: format!(
                "segment {} does not follow the one held before it",
                segment.id
            ),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_segment_follows_only_its_named_predecessor_in_the_same_ledger() {
        let first = Segment {
            ledger: "b".into(),
            id: "s1".into(),
            predecessor: None,
        };
        let second = Segment {
            ledger: "b".into(),
            id: "s2".into(),
            predecessor: Some("s1".into()),
        };
        assert!(follows(&first, None).is_ok());
        assert!(follows(&second, Some(&first)).is_ok());
        assert!(follows(&second, None).is_err());
        let foreign = Segment {
            ledger: "c".into(),
            ..first.clone()
        };
        assert!(follows(&second, Some(&foreign)).is_err());
    }
}

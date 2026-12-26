//! Moving along a sequence one place at a time.

use super::{next_ordinal, SequencePlace};
use crate::errors::{CommonError, CompatibilityError, ValidationError};

/// The next place, if the sequence still stands where the caller last saw it. If it has moved, somebody else was first and the
/// caller has to look again.
pub fn advance(
    current: &SequencePlace,
    last_seen: &SequencePlace,
    last: u64,
) -> Result<SequencePlace, CommonError> {
    if current.sequence != last_seen.sequence {
        return Err(CompatibilityError::TypeMismatch.into());
    }
    if current.ordinal != last_seen.ordinal {
        return Err(ValidationError::Conflict.into());
    }
    let ordinal = next_ordinal(current.ordinal, last)?;
    Ok(SequencePlace::new(current.sequence.clone(), ordinal))
}

/// Accept `next` only when it is the very next place. A gap and a repeat are both refused.
pub fn check_follows(previous: &SequencePlace, next: &SequencePlace) -> Result<(), CommonError> {
    if previous.sequence != next.sequence {
        Err(CompatibilityError::TypeMismatch.into())
    } else if previous.ordinal.checked_add(1) == Some(next.ordinal) {
        Ok(())
    } else {
        Err(ValidationError::Conflict.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::Name;
    use crate::primitives::identifiers::{Identifier, Namespace};
    use crate::primitives::sequences::compare_places;

    fn place(book: &str, ordinal: u64) -> SequencePlace {
        let kind = Name::new("journal").expect("a name");
        let sequence = Identifier::new(Namespace::everywhere(kind), book).expect("an id");
        SequencePlace::new(sequence, ordinal)
    }

    #[test]
    fn only_a_caller_who_saw_the_latest_place_may_move_on() {
        let (four, five) = (place("a", 4), place("a", 5));
        assert_eq!(advance(&five, &five, 9), Ok(place("a", 6)));
        assert_eq!(
            advance(&five, &four, 9),
            Err(ValidationError::Conflict.into())
        );
        assert!(advance(&five, &five, 5).is_err());
    }

    #[test]
    fn a_gap_and_a_repeat_are_refused() {
        let five = place("a", 5);
        assert_eq!(check_follows(&five, &place("a", 6)), Ok(()));
        for wrong in [4, 5, 7] {
            assert_eq!(
                check_follows(&five, &place("a", wrong)),
                Err(ValidationError::Conflict.into())
            );
        }
        assert!(check_follows(&place("a", u64::MAX), &place("a", 0)).is_err());
    }

    #[test]
    fn two_sequences_are_never_compared() {
        let (here, there) = (place("a", 5), place("b", 6));
        let refused = CompatibilityError::TypeMismatch;
        assert_eq!(compare_places(&here, &there), Err(refused));
        assert_eq!(check_follows(&here, &there), Err(refused.into()));
        assert_eq!(advance(&here, &there, 9), Err(refused.into()));
    }
}

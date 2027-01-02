//! Whether two results may be compared: only at one cut, under one authority and at a grade both can give. Two equal figures read
//! at different cuts agree in number and are still incomparable; a cut that is not known is never merged into one that is.

use crate::foundation::results::Grade;
use crate::foundation::versions::Version;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Comparison {
    /// Whether the two values are equal.
    pub numbers_agree: bool,
    /// Whether they may be compared at all.
    pub comparable: bool,
    pub why_not: Option<String>,
}

pub fn compare<T: PartialEq>(
    (left, left_cut, left_grade): (&T, Option<&Version>, Grade),
    (right, right_cut, right_grade): (&T, Option<&Version>, Grade),
) -> Comparison {
    let numbers_agree = left == right;
    let why_not = match (left_cut, right_cut) {
        (None, _) | (_, None) => Some("a cut is not known".to_owned()),
        (Some(a), Some(b)) if a != b => {
            Some(format!("read at {} and at {}", a.written(), b.written()))
        }
        _ if left_grade < Grade::Complete || right_grade < Grade::Complete => {
            Some("one of them covers only part of what was asked".to_owned())
        }
        _ => None,
    };
    Comparison {
        numbers_agree,
        comparable: why_not.is_none(),
        why_not,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_ledger_core::foundation::versions::StateEdition;

    #[test]
    fn two_tens_at_two_cuts_agree_in_number_and_cannot_be_compared() {
        let (c1, c2) = (Version::Cut(StateEdition(1)), Version::Cut(StateEdition(2)));
        let found = compare(
            (&10, Some(&c1), Grade::Complete),
            (&10, Some(&c2), Grade::Complete),
        );
        assert!(found.numbers_agree);
        assert!(!found.comparable);
        assert!(
            compare(
                (&10, Some(&c1), Grade::Complete),
                (&10, Some(&c1), Grade::Complete)
            )
            .comparable
        );
        assert!(
            !compare(
                (&10, None, Grade::Complete),
                (&10, Some(&c1), Grade::Complete)
            )
            .comparable
        );
    }
}

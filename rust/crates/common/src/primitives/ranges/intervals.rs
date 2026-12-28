//! A range of values that have an order.

use std::ops::Bound;

use super::{lower_order, upper_order};
use crate::errors::ValidationError;

/// A range, or nothing at all. An empty range is a proper answer; one whose ends are the wrong way round is an error.
///
/// Only the ends are looked at. Of whole numbers `(1, 2)` holds none, but that is not known here and it does not count as empty.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Interval<T>(Option<(Bound<T>, Bound<T>)>);

impl<T: Ord + Clone> Interval<T> {
    pub fn new(lower: Bound<T>, upper: Bound<T>) -> Result<Self, ValidationError> {
        use Bound::{Excluded, Included};
        if let (Included(from) | Excluded(from), Included(to) | Excluded(to)) = (&lower, &upper) {
            if from > to {
                return Err(ValidationError::Conflict);
            }
            let both_in = matches!((&lower, &upper), (Included(_), Included(_)));
            if from == to && !both_in {
                return Ok(Interval(None));
            }
        }
        Ok(Interval(Some((lower, upper))))
    }

    /// From `from` up to but not including `to`, so that ranges placed end to end count nothing twice.
    pub fn half_open(from: T, to: T) -> Result<Self, ValidationError> {
        Self::new(Bound::Included(from), Bound::Excluded(to))
    }

    pub fn empty() -> Self {
        Interval(None)
    }

    pub fn everything() -> Self {
        Interval(Some((Bound::Unbounded, Bound::Unbounded)))
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_none()
    }

    /// The lower and the upper end, unless it is empty.
    pub fn ends(&self) -> Option<(&Bound<T>, &Bound<T>)> {
        self.0.as_ref().map(|(lower, upper)| (lower, upper))
    }

    pub fn contains(&self, value: &T) -> bool {
        let at = Bound::Included(value);
        self.0.as_ref().is_some_and(|(lower, upper)| {
            lower_order(&lower.as_ref(), &at).is_le() && upper_order(&at, &upper.as_ref()).is_le()
        })
    }

    /// What is in both.
    pub fn overlap(&self, other: &Self) -> Self {
        let (Some((from_a, to_a)), Some((from_b, to_b))) = (&self.0, &other.0) else {
            return Self::empty();
        };
        let from = if lower_order(from_a, from_b).is_ge() {
            from_a
        } else {
            from_b
        };
        let to = if upper_order(to_a, to_b).is_le() {
            to_a
        } else {
            to_b
        };
        // ends the wrong way round mean the two do not meet
        Self::new(from.clone(), to.clone()).unwrap_or_else(|_| Self::empty())
    }

    /// Both as one range, if they overlap or one starts exactly where the other stops. A gap between them is an error.
    pub fn join(&self, other: &Self) -> Result<Self, ValidationError> {
        let (Some(a), Some(b)) = (&self.0, &other.0) else {
            return Ok(if self.is_empty() {
                other.clone()
            } else {
                self.clone()
            });
        };
        let (first, second) = if lower_order(&a.0, &b.0).is_le() {
            (a, b)
        } else {
            (b, a)
        };
        if self.overlap(other).is_empty() && !touch(&first.1, &second.0) {
            return Err(ValidationError::Conflict);
        }
        let to = if upper_order(&a.1, &b.1).is_ge() {
            &a.1
        } else {
            &b.1
        };
        Ok(Interval(Some((first.0.clone(), to.clone()))))
    }
}

/// One stops where the other starts, and exactly one of them has the value in between.
fn touch<T: Ord>(upper: &Bound<T>, lower: &Bound<T>) -> bool {
    match (upper, lower) {
        (Bound::Included(a), Bound::Excluded(b)) | (Bound::Excluded(a), Bound::Included(b)) => {
            a == b
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Bound::{Excluded, Included, Unbounded};

    fn half(from: i32, to: i32) -> Interval<i32> {
        Interval::half_open(from, to).expect("a range")
    }

    #[test]
    fn two_ranges_end_to_end_count_nothing_twice() {
        let (first, second) = (half(1, 2), half(2, 3));
        assert!(first.overlap(&second).is_empty());
        assert_eq!(first.join(&second), Ok(half(1, 3)));
        assert_eq!(second.join(&first), Ok(half(1, 3)));
        assert!(!first.contains(&2) && second.contains(&2));
    }

    #[test]
    fn empty_is_an_answer_and_backwards_is_an_error() {
        assert!(half(1, 1).is_empty());
        assert_eq!(Interval::half_open(2, 1), Err(ValidationError::Conflict));
        let one = Interval::new(Included(1), Included(1)).expect("a range");
        assert!(one.contains(&1) && !one.is_empty());
        assert_eq!(one.join(&Interval::empty()), Ok(one.clone()));
    }

    #[test]
    fn a_gap_is_not_joined_over_even_of_a_single_value() {
        let before = Interval::new(Unbounded, Excluded(5)).expect("a range");
        let after = Interval::new(Excluded(5), Unbounded).expect("a range");
        assert_eq!(before.join(&after), Err(ValidationError::Conflict));
        let from_five = Interval::new(Included(5), Unbounded).expect("a range");
        assert_eq!(before.join(&from_five), Ok(Interval::everything()));
    }

    #[test]
    fn overlap_and_join_agree_with_looking_at_every_value() {
        let ends = |at| [Unbounded, Included(at), Excluded(at)];
        let mut ranges = vec![Interval::empty()];
        for from in 0..4 {
            for to in from..4 {
                for lower in ends(from) {
                    for upper in ends(to) {
                        ranges.push(Interval::new(lower, upper).expect("in order"));
                    }
                }
            }
        }
        for a in &ranges {
            for b in &ranges {
                let (both, joined) = (a.overlap(b), a.join(b));
                for value in -1..5 {
                    let (in_a, in_b) = (a.contains(&value), b.contains(&value));
                    assert_eq!(both.contains(&value), in_a && in_b, "{a:?} {b:?}");
                    if let Ok(joined) = &joined {
                        assert_eq!(joined.contains(&value), in_a || in_b, "{a:?} {b:?}");
                    }
                }
                assert_eq!(joined, b.join(a));
            }
        }
    }
}

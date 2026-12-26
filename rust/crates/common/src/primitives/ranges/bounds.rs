//! Which of two ends reaches further.

use std::cmp::Ordering;
use std::ops::Bound;

/// Order of two lower ends: the one that starts earlier is less. An open end starts before everything, and `[1` before `(1`.
pub fn lower_order<T: Ord>(a: &Bound<T>, b: &Bound<T>) -> Ordering {
    order(a, b, Ordering::Less)
}

/// Order of two upper ends: the one that stops earlier is less. An open end stops after everything, and `1)` before `1]`.
pub fn upper_order<T: Ord>(a: &Bound<T>, b: &Bound<T>) -> Ordering {
    order(a, b, Ordering::Greater)
}

/// `reaching` is how an end that takes in more compares with one that takes in less.
fn order<T: Ord>(a: &Bound<T>, b: &Bound<T>, reaching: Ordering) -> Ordering {
    match (a, b) {
        (Bound::Unbounded, Bound::Unbounded) => Ordering::Equal,
        (Bound::Unbounded, _) => reaching,
        (_, Bound::Unbounded) => reaching.reverse(),
        (Bound::Included(a), Bound::Included(b)) | (Bound::Excluded(a), Bound::Excluded(b)) => {
            a.cmp(b)
        }
        (Bound::Included(a), Bound::Excluded(b)) => a.cmp(b).then(reaching),
        (Bound::Excluded(a), Bound::Included(b)) => a.cmp(b).then(reaching.reverse()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_end_that_takes_in_its_value_reaches_further() {
        use Bound::{Excluded, Included, Unbounded};
        let lower = [Unbounded, Included(1), Excluded(1), Included(2)];
        let upper = [Excluded(1), Included(1), Excluded(2), Unbounded];
        for a in 0..4 {
            for b in 0..4 {
                assert_eq!(lower_order(&lower[a], &lower[b]), a.cmp(&b));
                assert_eq!(upper_order(&upper[a], &upper[b]), a.cmp(&b));
            }
        }
    }
}

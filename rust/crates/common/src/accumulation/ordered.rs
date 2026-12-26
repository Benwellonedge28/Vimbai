//! Orders that leave nothing to chance.

use std::cmp::Ordering;
use std::collections::BTreeSet;

use crate::errors::ValidationError;

/// Sort, and refuse when two items have no order between them. The result would otherwise depend on how they happened to come in, and
/// so would who gets the last cent.
pub fn fully_ordered<T>(
    mut items: Vec<T>,
    compare: impl Fn(&T, &T) -> Ordering,
) -> Result<Vec<T>, ValidationError> {
    items.sort_by(&compare);
    let tied = |pair: &[T]| compare(&pair[0], &pair[1]).is_eq();
    if items.windows(2).any(tied) {
        return Err(ValidationError::Ambiguous);
    }
    Ok(items)
}

/// Each key once, in the order it first came.
pub fn first_seen<K: Ord + Clone>(keys: impl IntoIterator<Item = K>) -> Vec<K> {
    let mut seen = BTreeSet::new();
    keys.into_iter()
        .filter(|key| seen.insert(key.clone()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tie_is_an_error_until_the_caller_says_how_to_break_it() {
        let items = vec![(2, "b"), (1, "c"), (2, "a")];
        assert_eq!(
            fully_ordered(items.clone(), |a, b| a.0.cmp(&b.0)),
            Err(ValidationError::Ambiguous)
        );
        assert_eq!(
            fully_ordered(items, |a, b| a.cmp(b)),
            Ok(vec![(1, "c"), (2, "a"), (2, "b")])
        );
    }

    #[test]
    fn keys_are_listed_once_as_they_first_came() {
        assert_eq!(first_seen(["b", "a", "b", "c", "a"]), ["b", "a", "c"]);
    }
}

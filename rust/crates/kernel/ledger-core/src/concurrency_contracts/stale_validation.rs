//! A validation is tied to the editions it read. When any of them has moved, the old result stays on record as it was, but it no longer
//! says whether the entry may be posted now.

use std::collections::BTreeMap;

#[derive(Debug, PartialEq, Eq)]
pub enum Standing {
    Current,
    Stale { moved: Vec<String> },
}

pub fn standing(read: &BTreeMap<String, u64>, now: &BTreeMap<String, u64>) -> Standing {
    let moved: Vec<String> = read
        .iter()
        .filter(|(record, at)| now.get(*record) != Some(*at))
        .map(|(record, _)| record.clone())
        .collect();
    if moved.is_empty() {
        Standing::Current
    } else {
        Standing::Stale { moved }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_validation_against_period_edition_one_is_stale_at_edition_two() {
        let read = BTreeMap::from([("period:P".to_owned(), 1)]);
        assert_eq!(standing(&read, &read), Standing::Current);
        let now = BTreeMap::from([("period:P".to_owned(), 2)]);
        assert_eq!(
            standing(&read, &now),
            Standing::Stale {
                moved: vec!["period:P".into()]
            }
        );
    }
}

//! A replayed history is the same as the original only when it holds the same entries, by identity and edition. The same total over a
//! different set of entries is reported as a mismatch, with the totals agreeing shown beside it.

use std::collections::BTreeMap;

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub struct ReplayComparison {
    pub totals_agree: bool,
    pub only_original: Vec<String>,
    pub only_replay: Vec<String>,
    pub other_edition: Vec<String>,
}

impl ReplayComparison {
    pub fn equivalent(&self) -> bool {
        self.only_original.is_empty()
            && self.only_replay.is_empty()
            && self.other_edition.is_empty()
    }
}

pub fn compare(
    original: &BTreeMap<String, (u32, Money)>,
    replay: &BTreeMap<String, (u32, Money)>,
) -> ReplayComparison {
    let total =
        |all: &BTreeMap<String, (u32, Money)>| Money::sum(all.values().map(|(_, amount)| amount));
    ReplayComparison {
        totals_agree: total(original) == total(replay),
        only_original: original
            .keys()
            .filter(|id| !replay.contains_key(*id))
            .cloned()
            .collect(),
        only_replay: replay
            .keys()
            .filter(|id| !original.contains_key(*id))
            .cloned()
            .collect(),
        other_edition: original
            .iter()
            .filter(|(id, (edition, _))| replay.get(*id).is_some_and(|(other, _)| other != edition))
            .map(|(id, _)| id.clone())
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_twenty_with_one_entry_swapped_is_not_equivalent() {
        let m = |text: &str| Money::parse(text).unwrap();
        let original = BTreeMap::from([
            ("A".to_owned(), (1, m("10"))),
            ("C".to_owned(), (1, m("10"))),
        ]);
        let replay = BTreeMap::from([
            ("B".to_owned(), (1, m("10"))),
            ("C".to_owned(), (1, m("10"))),
        ]);
        let result = compare(&original, &replay);
        assert!(result.totals_agree);
        assert!(!result.equivalent());
        assert_eq!(
            (result.only_original, result.only_replay),
            (vec!["A".to_owned()], vec!["B".to_owned()])
        );
    }
}

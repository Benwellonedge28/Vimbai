//! Two lists of movements match only when they hold the same movements, by identity, with the same exact amounts. Equal totals over
//! different movements are not a match, and a movement on one side only is named.

use std::collections::BTreeMap;

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub struct MovementMatch {
    pub only_ours: Vec<String>,
    pub only_theirs: Vec<String>,
    pub different: Vec<String>,
}

impl MovementMatch {
    pub fn matched(&self) -> bool {
        self.only_ours.is_empty() && self.only_theirs.is_empty() && self.different.is_empty()
    }
}

pub fn match_movements(
    ours: &BTreeMap<String, Money>,
    theirs: &BTreeMap<String, Money>,
) -> MovementMatch {
    MovementMatch {
        only_ours: ours
            .keys()
            .filter(|id| !theirs.contains_key(*id))
            .cloned()
            .collect(),
        only_theirs: theirs
            .keys()
            .filter(|id| !ours.contains_key(*id))
            .cloned()
            .collect(),
        different: ours
            .iter()
            .filter(|(id, amount)| theirs.get(*id).is_some_and(|other| other != *amount))
            .map(|(id, _)| id.clone())
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_totals_over_different_movements_do_not_match() {
        let m = |text: &str| Money::parse(text).unwrap();
        let ours = BTreeMap::from([("a".to_owned(), m("5")), ("b".to_owned(), m("5"))]);
        let theirs = BTreeMap::from([("a".to_owned(), m("5")), ("c".to_owned(), m("5"))]);
        let result = match_movements(&ours, &theirs);
        assert!(!result.matched());
        assert_eq!(result.only_ours, vec!["b".to_owned()]);
        assert_eq!(result.only_theirs, vec!["c".to_owned()]);
        assert!(match_movements(&ours, &ours).matched());
    }
}

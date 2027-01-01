//! Everything a proposal read and relied on, with the edition read. These become the expected state the store checks at commit.

use std::collections::BTreeMap;

use crate::foundation::versions::StateEdition;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReadSet(BTreeMap<String, StateEdition>);

impl ReadSet {
    /// Records a read; reading one record twice at two editions keeps the first, since the proposal relied on it.
    pub fn read(&mut self, record: &str, edition: StateEdition) {
        self.0.entry(record.to_owned()).or_insert(edition);
    }

    pub fn expected(&self) -> &BTreeMap<String, StateEdition> {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::concurrency_contracts::expected_state::check_expected;

    #[test]
    fn what_was_read_is_what_the_commit_expects() {
        let mut reads = ReadSet::default();
        reads.read("account:1000", StateEdition(4));
        reads.read("account:1000", StateEdition(5));
        assert_eq!(reads.expected()["account:1000"], StateEdition(4));
        let now = BTreeMap::from([("account:1000".to_owned(), StateEdition(5))]);
        assert!(check_expected(reads.expected(), &now).is_err());
    }
}

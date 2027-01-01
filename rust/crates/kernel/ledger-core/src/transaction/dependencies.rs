//! What an assessment depended on, at the editions it read. A later edition is reported beside it as a mismatch; the assessment keeps
//! what it actually read.

use std::collections::BTreeMap;

use crate::foundation::versions::StateEdition;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mismatch {
    pub record: String,
    pub read: StateEdition,
    pub now: StateEdition,
}

pub fn mismatches(
    read: &BTreeMap<String, StateEdition>,
    now: &BTreeMap<String, StateEdition>,
) -> Vec<Mismatch> {
    read.iter()
        .filter_map(|(record, at)| {
            now.get(record)
                .filter(|current| *current != at)
                .map(|current| Mismatch {
                    record: record.clone(),
                    read: *at,
                    now: *current,
                })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_assessment_on_version_two_keeps_two_and_reports_three_beside_it() {
        let read = BTreeMap::from([("account:A".to_owned(), StateEdition(2))]);
        let now = BTreeMap::from([("account:A".to_owned(), StateEdition(3))]);
        assert_eq!(
            mismatches(&read, &now),
            vec![Mismatch {
                record: "account:A".into(),
                read: StateEdition(2),
                now: StateEdition(3)
            }]
        );
        assert_eq!(read["account:A"], StateEdition(2));
    }
}

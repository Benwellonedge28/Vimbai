//! The facts an entry must carry for its format are present; facts the ledger does not know are kept aside as unknown, never read as
//! something they might mean.

use std::collections::BTreeMap;

use crate::foundation::errors::LedgerError;
use crate::model::metadata::is_committed;

#[derive(Debug, PartialEq, Eq)]
pub struct Sorted<'a> {
    pub known: BTreeMap<&'a str, &'a str>,
    pub unknown: BTreeMap<&'a str, &'a str>,
}

pub fn sort_metadata<'a>(
    given: &'a BTreeMap<String, String>,
    required: &[&str],
) -> Result<Sorted<'a>, LedgerError> {
    if let Some(missing) = required.iter().find(|key| !given.contains_key(**key)) {
        return Err(LedgerError::Unreadable {
            what: "a required fact",
            said: (*missing).to_owned(),
        });
    }
    let mut out = Sorted {
        known: BTreeMap::new(),
        unknown: BTreeMap::new(),
    };
    for (key, value) in given {
        let side = if is_committed(key) {
            &mut out.known
        } else {
            &mut out.unknown
        };
        side.insert(key.as_str(), value.as_str());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_fact_is_kept_aside_and_a_missing_required_one_is_refused() {
        let given = BTreeMap::from([
            ("status".to_owned(), "posted".to_owned()),
            ("colour".to_owned(), "red".to_owned()),
        ]);
        let sorted = sort_metadata(&given, &["status"]).unwrap();
        assert_eq!(sorted.unknown.get("colour"), Some(&"red"));
        assert!(sorted.known.contains_key("status"));
        assert!(sort_metadata(&given, &["recorded_at"]).is_err());
    }
}

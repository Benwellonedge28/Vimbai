//! Extracting a collection from a package: only records the collection names, only once the package is complete.

use std::collections::{BTreeMap, BTreeSet};

use crate::errors::BookError;

pub fn extract(
    named: &BTreeSet<String>,
    packaged: &BTreeMap<String, Vec<u8>>,
) -> Result<BTreeMap<String, Vec<u8>>, BookError> {
    if let Some(missing) = named.iter().find(|record| !packaged.contains_key(*record)) {
        return Err(BookError::IncompleteEvidence(format!(
            "Record {missing} is not in the package."
        )));
    }
    Ok(packaged
        .iter()
        .filter(|(record, _)| named.contains(*record))
        .map(|(record, bytes)| (record.clone(), bytes.clone()))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_named_records_come_out() {
        let named: BTreeSet<String> = ["r1".into()].into();
        let packaged: BTreeMap<String, Vec<u8>> = [
            ("r1".to_string(), b"a".to_vec()),
            ("stray".to_string(), b"b".to_vec()),
        ]
        .into();
        assert_eq!(extract(&named, &packaged).unwrap().len(), 1);
        assert!(extract(&["r2".to_string()].into(), &packaged).is_err());
    }
}

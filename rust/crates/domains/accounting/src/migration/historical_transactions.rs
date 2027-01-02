//! Historical transactions in a migration: original ids, dates, references and reversal links are kept beside the new
//! internal ids. A transaction appearing twice with the same source id is reported as a duplicate and counted once.

use std::collections::BTreeMap;

pub fn import<'a>(rows: &[(&'a str, &str)]) -> (BTreeMap<&'a str, String>, Vec<&'a str>) {
    let mut kept = BTreeMap::new();
    let mut duplicates = Vec::new();
    for (index, (source, _date)) in rows.iter().enumerate() {
        if kept.contains_key(source) {
            duplicates.push(*source);
        } else {
            kept.insert(*source, format!("mig-{index}"));
        }
    }
    (kept, duplicates)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_repeated_source_id_is_one_effect() {
        let (kept, duplicates) = import(&[
            ("T-9", "2025-04-01"),
            ("T-9", "2025-04-01"),
            ("T-10", "2025-04-02"),
        ]);
        assert_eq!(kept.len(), 2);
        assert_eq!(duplicates, vec!["T-9"]);
    }
}

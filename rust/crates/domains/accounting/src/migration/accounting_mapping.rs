//! The migration crosswalk: each legacy account and source keeps its identity and maps to one target. Two legacy accounts
//! both named Cash stay two accounts, and an unmapped one is flagged; labels never make two accounts the same.

use std::collections::BTreeMap;

pub fn crosswalk<'a>(
    legacy: &[(&'a str, &str)],
    mapping: &BTreeMap<&str, &'a str>,
) -> (Vec<(&'a str, &'a str)>, Vec<&'a str>) {
    let mut mapped = Vec::new();
    let mut missing = Vec::new();
    for (id, _label) in legacy {
        match mapping.get(id) {
            Some(target) => mapped.push((*id, *target)),
            None => missing.push(*id),
        }
    }
    (mapped, missing)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_labels_stay_separate() {
        let mapping = BTreeMap::from([("L1", "acc-100"), ("L2", "acc-101")]);
        let (mapped, missing) =
            crosswalk(&[("L1", "Cash"), ("L2", "Cash"), ("L3", "Petty")], &mapping);
        assert_eq!(mapped, vec![("L1", "acc-100"), ("L2", "acc-101")]);
        assert_eq!(missing, vec!["L3"]);
    }
}

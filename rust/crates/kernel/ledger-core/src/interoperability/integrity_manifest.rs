//! A manifest of what an export holds: its edition and the members expected. Reading the export is one question; whether every expected
//! member was found is another, reported apart.

use std::collections::BTreeSet;

#[derive(Debug, PartialEq, Eq)]
pub struct ManifestCheck {
    pub decoded: bool,
    pub missing: Vec<String>,
    pub unexpected: Vec<String>,
}

pub fn check_manifest(
    expected: &BTreeSet<String>,
    found: &BTreeSet<String>,
    decoded: bool,
) -> ManifestCheck {
    ManifestCheck {
        decoded,
        missing: expected.difference(found).cloned().collect(),
        unexpected: found.difference(expected).cloned().collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_export_that_reads_cleanly_can_still_miss_a_member() {
        let set = |all: &[&str]| {
            all.iter()
                .map(|one| (*one).to_owned())
                .collect::<BTreeSet<_>>()
        };
        let result = check_manifest(&set(&["e1", "e2"]), &set(&["e1"]), true);
        assert!(result.decoded);
        assert_eq!(result.missing, vec!["e2".to_owned()]);
    }
}

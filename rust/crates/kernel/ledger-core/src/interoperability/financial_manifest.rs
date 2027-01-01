//! A manifest of financial records sent to another system. Each expected record is present, withheld on purpose, or left out; the three
//! are reported apart, and a manifest with anything left out is incomplete.

use std::collections::BTreeSet;

#[derive(Debug, PartialEq, Eq)]
pub struct ManifestCoverage {
    pub withheld: Vec<String>,
    pub omitted: Vec<String>,
    pub complete: bool,
}

pub fn coverage(
    expected: &BTreeSet<String>,
    present: &BTreeSet<String>,
    withheld: &BTreeSet<String>,
) -> ManifestCoverage {
    let omitted: Vec<String> = expected
        .iter()
        .filter(|one| !present.contains(*one) && !withheld.contains(*one))
        .cloned()
        .collect();
    let withheld: Vec<String> = expected.intersection(withheld).cloned().collect();
    ManifestCoverage {
        complete: omitted.is_empty() && withheld.is_empty(),
        withheld,
        omitted,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn withheld_and_left_out_are_told_apart() {
        let set = |all: &[&str]| {
            all.iter()
                .map(|one| (*one).to_owned())
                .collect::<BTreeSet<_>>()
        };
        let result = coverage(&set(&["A", "B", "C"]), &set(&["A"]), &set(&["B"]));
        assert_eq!(result.withheld, vec!["B".to_owned()]);
        assert_eq!(result.omitted, vec!["C".to_owned()]);
        assert!(!result.complete);
    }
}

//! What a verification covered, by the places expected: seen, withheld from the verifier, or not known. Only a span with nothing withheld
//! or unknown is complete.

use std::collections::BTreeSet;

#[derive(Debug, PartialEq, Eq)]
pub struct Coverage {
    pub withheld: Vec<u64>,
    pub unknown: Vec<u64>,
}

impl Coverage {
    pub fn complete(&self) -> bool {
        self.withheld.is_empty() && self.unknown.is_empty()
    }
}

pub fn coverage(
    from: u64,
    through: u64,
    seen: &BTreeSet<u64>,
    withheld: &BTreeSet<u64>,
) -> Coverage {
    Coverage {
        withheld: (from..=through)
            .filter(|at| withheld.contains(at))
            .collect(),
        unknown: (from..=through)
            .filter(|at| !seen.contains(at) && !withheld.contains(at))
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn withheld_and_unknown_places_are_named_apart() {
        let result = coverage(1, 5, &BTreeSet::from([1, 2, 4]), &BTreeSet::from([3]));
        assert_eq!(
            result,
            Coverage {
                withheld: vec![3],
                unknown: vec![5]
            }
        );
        assert!(!result.complete());
        assert!(coverage(1, 2, &BTreeSet::from([1, 2]), &BTreeSet::new()).complete());
    }
}

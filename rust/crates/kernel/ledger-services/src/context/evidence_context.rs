//! The sources a request expects evidence from, and which of them answered. A source that did not answer is named as unavailable,
//! never dropped from the list or treated as empty.

use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SourceState {
    Observed,
    Unavailable,
}

pub fn gathered(expected: &[&str], answered: &[&str]) -> BTreeMap<String, SourceState> {
    expected
        .iter()
        .map(|source| {
            let state = if answered.contains(source) {
                SourceState::Observed
            } else {
                SourceState::Unavailable
            };
            ((*source).to_owned(), state)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_a_observed_and_b_unavailable() {
        let found = gathered(&["A", "B"], &["A"]);
        assert_eq!(found["A"], SourceState::Observed);
        assert_eq!(found["B"], SourceState::Unavailable);
    }
}

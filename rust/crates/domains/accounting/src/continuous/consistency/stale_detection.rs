//! Stale detection: dependencies are compared against a version vector, and only the outputs that depend on something
//! that moved are invalidated.

use std::collections::BTreeMap;

pub fn stale<'a>(
    outputs: &'a [(&str, Vec<(&str, u64)>)],
    current: &BTreeMap<&str, u64>,
) -> Vec<&'a str> {
    outputs
        .iter()
        .filter(|(_, depends)| {
            depends.iter().any(|(dependency, version)| {
                current.get(dependency).is_some_and(|now| now > version)
            })
        })
        .map(|(output, _)| *output)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_dependent_outputs_go_stale() {
        let outputs = vec![
            ("january pl", vec![("policy", 1), ("facts", 5)]),
            ("fixed asset register", vec![("assets", 2)]),
        ];
        let current = BTreeMap::from([("policy", 2), ("facts", 5), ("assets", 2)]);
        assert_eq!(stale(&outputs, &current), vec!["january pl"]);
    }
}

//! A restore plan, frozen before it runs: the source Book and container version, where it goes, the order components
//! are restored in (what a component needs comes first), and the decisions already taken.

use std::collections::BTreeMap;

use crate::errors::BookError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub source_book: String,
    pub container_version: (u16, u16),
    pub target_scope: String,
    pub order: Vec<String>,
}

/// Order components so each comes after what it needs. A cycle is refused.
pub fn order(needs: &BTreeMap<String, Vec<String>>) -> Result<Vec<String>, BookError> {
    let mut done: Vec<String> = Vec::new();
    while done.len() < needs.len() {
        let next = needs
            .iter()
            .find(|(component, wanted)| {
                !done.contains(component)
                    && wanted
                        .iter()
                        .all(|need| done.contains(need) || !needs.contains_key(need))
            })
            .map(|(component, _)| component.clone());
        match next {
            Some(component) => done.push(component),
            None => {
                return Err(BookError::Conflict(
                    "These components need each other; no restore order exists.".into(),
                ))
            }
        }
    }
    Ok(done)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn needs_come_first_and_cycles_are_refused() {
        let needs: BTreeMap<String, Vec<String>> = [
            ("payroll".into(), vec!["ledger".into()]),
            ("ledger".into(), vec![]),
        ]
        .into();
        assert_eq!(order(&needs).unwrap(), ["ledger", "payroll"]);
        let cycle: BTreeMap<String, Vec<String>> = [
            ("a".into(), vec!["b".into()]),
            ("b".into(), vec!["a".into()]),
        ]
        .into();
        assert!(order(&cycle).is_err());
    }
}

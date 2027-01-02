//! A parent link is valid only inside one chart, never to itself and never round in a circle.

use std::collections::BTreeMap;

use crate::account_reference::descriptor::AccountDescriptor;

pub fn problems(accounts: &[AccountDescriptor]) -> Vec<String> {
    let parents: BTreeMap<&str, &str> = accounts
        .iter()
        .filter_map(|one| {
            one.parent
                .as_deref()
                .map(|parent| (one.number.as_str(), parent))
        })
        .collect();
    let mut found = Vec::new();
    for (child, parent) in &parents {
        if child == parent {
            found.push(format!("{child} is its own parent"));
            continue;
        }
        if !accounts.iter().any(|one| one.number == *parent) {
            found.push(format!(
                "{child} sits under {parent}, which is not in this chart"
            ));
            continue;
        }
        let mut seen = vec![*child];
        let mut at = *parent;
        while let Some(next) = parents.get(at) {
            if seen.contains(&at) {
                break;
            }
            seen.push(at);
            if *next == *child {
                found.push(format!("{child} sits under itself through {at}"));
                break;
            }
            at = next;
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn chart(links: &[(&str, &str)]) -> Vec<AccountDescriptor> {
        links
            .iter()
            .map(|(number, parent)| {
                AccountDescriptor::of(
                    &json!({"account_number": number, "parent_account_number": parent}),
                )
            })
            .collect()
    }

    #[test]
    fn a_self_edge_a_stranger_and_a_circle_are_each_named() {
        assert!(problems(&chart(&[("1000", ""), ("1010", "1000")])).is_empty());
        assert_eq!(
            problems(&chart(&[("1000", "1000")])),
            vec!["1000 is its own parent"]
        );
        assert!(problems(&chart(&[("1010", "9000")]))[0].contains("not in this chart"));
        assert!(problems(&chart(&[("1", "2"), ("2", "1")]))
            .iter()
            .any(|one| one.contains("under itself")));
    }
}

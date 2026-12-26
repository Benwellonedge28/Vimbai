//! The check on the list of cases itself.

use super::{inventory_faults, Answer, Case, Inventory};

pub fn run(case: &Case) -> Option<Answer> {
    if case.operation != "inventory" {
        return None;
    }
    let read = |name: &str| -> Inventory {
        let groups = case.list(name).into_iter().map(|group| {
            let (group, ids) = group.split_once(':').expect("group:ids");
            (group, ids.split_whitespace().collect())
        });
        groups.collect()
    };
    let faults = inventory_faults(&case.list("required"), &read("listed"), &read("found"));
    Some(Ok(match faults.is_empty() {
        true => "complete".to_string(),
        false => faults.join("; "),
    }))
}

//! Each correction names an entry that exists, no entry is corrected twice, and no correction corrects itself round a loop.

use std::collections::{BTreeMap, BTreeSet};

use crate::financial_integrity::check_status::Status;
use crate::financial_integrity::evidence::Evidence;

pub fn check(evidence: &Evidence) -> Status {
    let Some(corrections) = &evidence.corrections else {
        return Status::Indeterminate("no corrections were given".into());
    };
    let posted: BTreeSet<&str> = evidence
        .journal
        .posted
        .iter()
        .map(|entry| entry.reference.id.as_str())
        .collect();
    let mut problems = Vec::new();
    let mut corrected: BTreeMap<&str, &str> = BTreeMap::new();
    for (by, original) in corrections {
        if !posted.contains(original.as_str()) {
            problems.push(format!(
                "entry {by} corrects {original}, which is not in the journal"
            ));
        }
        if let Some(earlier) = corrected.insert(original.as_str(), by.as_str()) {
            problems.push(format!(
                "entry {original} is corrected by both {earlier} and {by}"
            ));
        }
    }
    let corrects: BTreeMap<&str, &str> = corrections
        .iter()
        .map(|(by, original)| (by.as_str(), original.as_str()))
        .collect();
    for start in corrects.keys() {
        let mut at = *start;
        for _ in 0..corrects.len() {
            let Some(next) = corrects.get(at) else { break };
            at = next;
            if at == *start {
                problems.push(format!("the corrections of {start} go round in a loop"));
                break;
            }
        }
    }
    Status::of_problems(problems)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::financial_integrity::evidence::Evidence;
    use crate::foundation::ServiceScope;
    use crate::journal_read::journal_reader::from_rows;
    use serde_json::json;

    #[test]
    fn a_loop_and_a_second_correction_are_found() {
        let rows: Vec<_> = ["a", "b", "c"]
            .iter()
            .map(|id| json!({"id": id, "status": "posted", "lines": [{"account_number": "1", "debit": "1", "credit": "0"}, {"account_number": "2", "debit": "0", "credit": "1"}]}))
            .collect();
        let mut evidence = Evidence::of_journal(
            ServiceScope::book("u", "b").unwrap(),
            1,
            from_rows("b", &rows).unwrap(),
            Default::default(),
        );
        evidence.corrections = Some(vec![
            ("b".into(), "a".into()),
            ("a".into(), "b".into()),
            ("c".into(), "a".into()),
        ]);
        let Status::Fail(found) = check(&evidence) else {
            panic!("expected a failure")
        };
        assert!(found.iter().any(|one| one.contains("loop")));
        assert!(found.iter().any(|one| one.contains("corrected by both")));
    }
}

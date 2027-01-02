//! No two posted entries share an id with different contents. The same entry read twice is a repeated delivery, not a duplicate.

use std::collections::BTreeMap;

use crate::financial_integrity::check_status::Status;
use crate::financial_integrity::evidence::Evidence;
use crate::journal_read::journal_reader::JournalRecord;

pub fn check(evidence: &Evidence) -> Status {
    let mut seen: BTreeMap<&str, &JournalRecord> = BTreeMap::new();
    let mut problems = Vec::new();
    for entry in &evidence.journal.posted {
        match seen.get(entry.reference.id.as_str()) {
            Some(earlier) if *earlier != entry => problems.push(format!(
                "two different entries carry the id {}",
                entry.reference.id
            )),
            Some(_) => {}
            None => {
                seen.insert(entry.reference.id.as_str(), entry);
            }
        }
    }
    Status::of_problems(problems)
}

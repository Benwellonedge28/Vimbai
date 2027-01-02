//! Every entry checked belongs to the Book the run is for.

use crate::financial_integrity::check_status::Status;
use crate::financial_integrity::evidence::Evidence;
use crate::journal_read::verification::scope::only_this_book;

pub fn check(evidence: &Evidence) -> Status {
    let all: Vec<_> = evidence
        .journal
        .posted
        .iter()
        .chain(evidence.journal.pending.iter())
        .cloned()
        .collect();
    match only_this_book(&evidence.scope, &all) {
        Ok(()) => Status::Pass,
        Err(_) => Status::Fail(vec!["an entry of another Book was read".into()]),
    }
}

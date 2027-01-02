//! Each posted entry has an id, the lines it declares, and lines that make a double entry.

use crate::financial_integrity::check_status::Status;
use crate::financial_integrity::evidence::Evidence;
use crate::journal_read::verification::structure::problems;

pub fn check(evidence: &Evidence) -> Status {
    Status::of_problems(evidence.journal.posted.iter().flat_map(problems).collect())
}

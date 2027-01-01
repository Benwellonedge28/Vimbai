//! No entry was recorded into a period after the period was closed.

use crate::financial_integrity::check_status::Status;
use crate::financial_integrity::evidence::Evidence;

pub fn check(evidence: &Evidence) -> Status {
    let Some(periods) = &evidence.periods else {
        return Status::Indeterminate("no periods were given".into());
    };
    let mut problems = Vec::new();
    for period in periods {
        let Some(closed) = &period.closed_at else {
            continue;
        };
        for entry in &evidence.journal.posted {
            let inside = period.from.as_str() <= entry.effective.as_str()
                && entry.effective.as_str() <= period.until.as_str();
            if inside && !entry.recorded.is_empty() && entry.recorded.as_str() > closed.as_str() {
                problems.push(format!(
                    "entry {} is dated {} and was recorded {} after the period closed {}",
                    entry.reference.id, entry.effective, entry.recorded, closed
                ));
            }
        }
    }
    Status::of_problems(problems)
}

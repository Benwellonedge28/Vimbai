//! How far a run got: the last check finished, under which edition, and its outcome. A check not recorded here is run again.

use crate::financial_integrity::check_catalogue::Check;
use crate::financial_integrity::check_status::Status;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checkpoint {
    pub edition: u64,
    pub finished: Vec<(Check, Status)>,
}

impl Checkpoint {
    pub fn record(&self, check: Check, status: Status) -> Self {
        let mut next = self.clone();
        next.finished.retain(|(done, _)| *done != check);
        next.finished.push((check, status));
        next
    }

    pub fn done(&self, check: Check) -> bool {
        self.finished.iter().any(|(done, _)| *done == check)
    }
}

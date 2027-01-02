//! The chain walked covers every posted entry, so none sits outside it.

use crate::financial_integrity::check_status::Status;
use crate::financial_integrity::evidence::Evidence;

pub fn check(evidence: &Evidence) -> Status {
    let Some(chain) = &evidence.chain else {
        return Status::Indeterminate("the stamps were not verified".into());
    };
    let posted = evidence.journal.posted.len();
    if chain.entries_checked == posted {
        Status::Pass
    } else {
        Status::Fail(vec![format!(
            "the chain walked {} entries and the journal holds {posted}",
            chain.entries_checked
        )])
    }
}

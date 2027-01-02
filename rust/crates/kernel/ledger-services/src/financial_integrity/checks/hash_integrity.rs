//! The stamps, as their owner's verifier found them. This says the stored entries are unchanged; it does not say none are missing.

use crate::financial_integrity::check_status::Status;
use crate::financial_integrity::evidence::Evidence;

pub fn check(evidence: &Evidence) -> Status {
    match &evidence.chain {
        None => Status::Indeterminate("the stamps were not verified".into()),
        Some(chain) if chain.valid => Status::Pass,
        Some(chain) => Status::Fail(if chain.problems.is_empty() {
            vec!["the stamps do not verify".into()]
        } else {
            chain.problems.clone()
        }),
    }
}

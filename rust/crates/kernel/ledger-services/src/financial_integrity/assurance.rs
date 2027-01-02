//! The grade a run earned: the highest grade whose mandatory checks all ran and passed. A partly read Book earns no more than partial.

use std::collections::BTreeMap;

use crate::financial_integrity::check_catalogue::{mandatory, Check};
use crate::financial_integrity::check_status::Status;
use crate::foundation::results::Grade;

pub fn achieved(outcomes: &BTreeMap<Check, Status>, whole_book: bool) -> Grade {
    let passes = |grade: Grade| {
        mandatory(grade)
            .iter()
            .all(|check| outcomes.get(check).is_some_and(Status::passed))
    };
    if !whole_book {
        return if outcomes.values().any(Status::passed) {
            Grade::Partial
        } else {
            Grade::Unknown
        };
    }
    if passes(Grade::Verified) {
        Grade::Verified
    } else if passes(Grade::Complete) {
        Grade::Complete
    } else if outcomes.values().any(Status::passed) {
        Grade::Partial
    } else {
        Grade::Unknown
    }
}

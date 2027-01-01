//! How serious a finding is. A check that could not get its evidence has no severity; it stays indeterminate.

use crate::financial_integrity::check_status::Status;
use crate::financial_integrity::findings::classification::Classification;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Notice,
    Serious,
}

pub fn of(status: &Status, classification: Classification) -> Option<Severity> {
    match status {
        Status::Fail(_) if classification == Classification::Records => Some(Severity::Notice),
        Status::Fail(_) => Some(Severity::Serious),
        _ => None,
    }
}

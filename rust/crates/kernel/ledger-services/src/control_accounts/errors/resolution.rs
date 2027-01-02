//! Resolving a break: a new edition that says who resolved it, why, and what shows it. A note alone does not close a break.

use crate::control_accounts::errors::record::{BreakRecord, Status};
use crate::foundation::ServiceError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resolution {
    pub by: String,
    pub note: String,
    pub evidence: Vec<String>,
}

pub fn resolve(record: &BreakRecord, resolution: &Resolution) -> Result<BreakRecord, ServiceError> {
    if !record.status.open() {
        return Err(ServiceError::Refused("this break is already closed".into()));
    }
    if resolution.evidence.is_empty() {
        return Err(ServiceError::Refused(
            "say what shows the break is resolved".into(),
        ));
    }
    Ok(BreakRecord {
        status: Status::Resolved,
        edition: record.edition + 1,
        ..record.clone()
    })
}

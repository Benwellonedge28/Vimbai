//! A write-off is a posting made in the ledger; a break refers to it by the entry and its amount. A status word alone is no proof.

use vimbai_common::Money;

use crate::control_accounts::errors::record::BreakRecord;
use crate::foundation::ServiceError;

pub fn refers_to(
    record: &BreakRecord,
    entry: Option<&str>,
    posted: &Money,
) -> Result<(), ServiceError> {
    let Some(_) = entry else {
        return Err(ServiceError::Refused(
            "a write-off names the entry that posted it".into(),
        ));
    };
    let residual = record.observed.minus(&record.expected).abs();
    if posted.abs() != residual {
        return Err(ServiceError::Refused(
            "the entry does not write off this break's amount".into(),
        ));
    }
    Ok(())
}

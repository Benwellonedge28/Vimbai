//! Who a break is assigned to. An assignment made against an older edition of the break is refused, so two people cannot overwrite
//! each other unseen.

use crate::control_accounts::errors::record::BreakRecord;
use crate::foundation::ServiceError;

pub fn assign(
    record: &BreakRecord,
    seen_edition: u64,
    to: &str,
) -> Result<(String, u64), ServiceError> {
    if seen_edition != record.edition {
        return Err(ServiceError::Refused(
            "this break changed since you opened it".into(),
        ));
    }
    if to.trim().is_empty() {
        return Err(ServiceError::Refused("name who the break is for".into()));
    }
    Ok((to.to_owned(), record.edition + 1))
}

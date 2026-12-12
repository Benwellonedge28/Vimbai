//! Recheck the lifetime of the identity evidence at evaluation time.

use crate::{context::builder::SecurityContext, foundation::errors::SecurityError};

pub(in crate::evaluation) fn require_current(
    context: &SecurityContext,
    unix_micros: i64,
) -> Result<i64, SecurityError> {
    let unix_seconds = unix_micros.div_euclid(1_000_000);
    context.require_current(unix_seconds)?;
    Ok(unix_seconds)
}

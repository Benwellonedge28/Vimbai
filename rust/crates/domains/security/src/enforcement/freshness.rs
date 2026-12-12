//! Bound a protected disclosure to the current session and authority snapshot.

use vimbai_common::clock::unix_microseconds;
use vimbai_store::StoreError;

use crate::context::builder::SecurityContext;

pub(crate) fn disclosure_time(context: &SecurityContext) -> Result<i64, StoreError> {
    if context.journal_admission().is_none() {
        return Err(StoreError::Forbidden(
            "protected ledger reads require durable admission".into(),
        ));
    }
    unix_microseconds()
        .ok_or_else(|| StoreError::Graph("ledger disclosure clock unavailable".into()))
}

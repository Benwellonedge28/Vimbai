//! Prepare a native fence for an already registered and authenticated replica device.

use vimbai_store::{
    journal_admission::JournalRecordFence, shared::SharedRecords, BookScope, Graph, RecordKind,
    StoreError,
};

use super::{authentication_contract::require_device_binding, revoked_peer::require_active};
use crate::foundation::validation::identifier;

pub fn registered_peer(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    device: &str,
    kind: RecordKind,
) -> Result<JournalRecordFence, StoreError> {
    identifier(device).map_err(|_| not_admitted())?;
    let record = SharedRecords::new(graph, kind)
        .get(&scope.book_id, device)
        .map_err(|error| match error {
            StoreError::NotFound => not_admitted(),
            other => other,
        })?;
    require_device_binding(scope, device, &record)?;
    require_active(&record)?;
    JournalRecordFence::from_book(
        kind,
        &scope.book_id,
        &record,
        &[
            "member_user_id",
            "device_id",
            "active",
            "revoked_at",
            "restored",
            "quarantine_id",
            "quarantined_at_micros",
        ],
    )
}

pub(super) fn not_admitted() -> StoreError {
    StoreError::Forbidden("verified offline replica device is not admitted".into())
}

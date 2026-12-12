//! Read legacy revision markers and stamp new revisions with server time.

use serde_json::{json, Value};
use vimbai_store::{read::field, BookScope};

pub(crate) fn policy_revision(record: &Value) -> &str {
    match field(record, "revision") {
        "" => "legacy",
        revision => revision,
    }
}

pub(crate) fn stamp_revision(fields: &mut Value, scope: &BookScope) {
    fields["revision"] = json!(vimbai_common::ids::service_id());
    fields["revision_actor_id"] = json!(scope.user_id);
    fields["revision_recorded_at"] = json!(vimbai_common::dates::written_at(
        vimbai_common::clock::moment()
    ));
}


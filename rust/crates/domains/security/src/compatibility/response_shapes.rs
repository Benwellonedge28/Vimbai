//! Merge historical simulation metadata into the published attempt shape.

use serde_json::Value;

use super::evidence_migration;

pub(crate) fn apply_simulation_metadata(
    answer: &mut serde_json::Map<String, Value>,
    record: &Value,
) {
    if let Value::Object(metadata) = evidence_migration::describe_simulation(record) {
        answer.extend(metadata);
    }
}

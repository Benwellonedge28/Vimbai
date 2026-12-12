//! Evidence of a comparison under a known classification version.

use serde_json::{json, Value};
use vimbai_store::StoreError;

use super::{
    assignments::Assignment,
    dominance::dominates,
    model::Classification,
    registry::ClassificationRegistry,
};

pub fn compare_assignment(
    registry: &ClassificationRegistry,
    assignment: &Assignment,
    book_id: &str,
    subject_id: &str,
    required: &Classification,
) -> Result<Value, StoreError> {
    let clearance = assignment.for_subject(book_id, subject_id)?;
    let allowed = dominates(registry, clearance, required)?;
    Ok(json!({
        "registry_version": registry.version(),
        "held_classification": clearance.classification().label,
        "required_classification": required.label,
        "dominates": allowed,
    }))
}

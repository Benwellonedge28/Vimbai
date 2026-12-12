//! Clearance floor comparison under the selected simulation contract.

use vimbai_store::StoreError;

use crate::{
    classification::dominance::builtin_dominates,
    compatibility::clearance_mapping::legacy_meets_floor,
};

pub(super) fn meets_floor(held: &str, floor: &str, strict: bool) -> Result<bool, StoreError> {
    if strict {
        builtin_dominates(held, floor)
    } else {
        Ok(legacy_meets_floor(held, floor))
    }
}

pub(in crate::evaluation) fn meets_requirement(
    registry: &crate::classification::registry::ClassificationRegistry,
    assignment: &crate::classification::assignments::Assignment,
    scope: &vimbai_store::BookScope,
    required: &crate::classification::model::Classification,
) -> Result<bool, StoreError> {
    let held = assignment.for_subject(&scope.book_id, &scope.user_id)?;
    crate::classification::dominance::dominates(registry, held, required)
}

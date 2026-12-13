//! Enforce both rank and compartment requirements.

use vimbai_store::StoreError;

use super::{
    clearance::Clearance,
    compartments::covers,
    hierarchy,
    model::Classification,
    registry::{builtin_rank, ClassificationRegistry},
    validation::unknown,
};

pub(crate) fn builtin_dominates(held: &str, required: &str) -> Result<bool, StoreError> {
    Ok(hierarchy::dominates(
        builtin_rank(held).ok_or_else(unknown)?,
        builtin_rank(required).ok_or_else(unknown)?,
    ))
}

pub fn dominates(
    registry: &ClassificationRegistry,
    held: &Clearance,
    required: &Classification,
) -> Result<bool, StoreError> {
    let held = held.classification();
    let held_rank = registry.validate(held)?;
    let required_rank = registry.validate(required)?;
    Ok(hierarchy::dominates(held_rank, required_rank)
        && covers(&held.compartments, &required.compartments))
}

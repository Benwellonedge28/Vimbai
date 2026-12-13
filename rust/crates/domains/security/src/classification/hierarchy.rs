//! Ordering rules for named clearance levels.

use std::collections::BTreeMap;

use vimbai_store::{read::refused, StoreError};

use super::{model::Definition, validation::identifier};

pub(super) fn ordered(
    definitions: impl IntoIterator<Item = Definition>,
) -> Result<BTreeMap<String, u32>, StoreError> {
    let mut levels = BTreeMap::new();
    for definition in definitions {
        identifier(&definition.label)?;
        if levels.insert(definition.label, definition.rank).is_some() {
            return Err(refused("duplicate classification label"));
        }
    }
    if levels.is_empty() {
        return Err(refused("classification registry needs a level"));
    }
    Ok(levels)
}

pub(super) fn dominates(held_rank: u32, required_rank: u32) -> bool {
    held_rank >= required_rank
}

//! Require an explicit mapping when converting an earlier classification label.

use std::collections::{BTreeMap, BTreeSet};

use vimbai_store::{read::refused, StoreError};

use super::{model::Classification, registry::ClassificationRegistry};

pub fn migrate_label(
    label: &str,
    approved_mapping: &BTreeMap<String, String>,
    registry: &ClassificationRegistry,
) -> Result<Classification, StoreError> {
    let mapped = approved_mapping
        .get(label)
        .ok_or_else(|| refused("legacy classification needs an approved mapping"))?;
    let classification = Classification {
        registry_version: registry.version().to_owned(),
        label: mapped.clone(),
        compartments: BTreeSet::new(),
    };
    registry.validate(&classification)?;
    Ok(classification)
}

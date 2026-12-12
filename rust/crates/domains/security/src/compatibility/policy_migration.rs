//! Prepare an explicitly mapped classification upgrade for a stored policy.

use std::collections::BTreeMap;

use serde_json::Value;
use vimbai_store::{
    read::{field, refused, text},
    StoreError,
};

use crate::{
    classification::{
        migration::migrate_label, model::Classification, registry::ClassificationRegistry,
    },
    policies::versioning::revision::policy_revision,
};

/// Classification upgrade data to review before publication.
#[derive(Debug, Eq, PartialEq)]
pub struct ClassificationUpgrade {
    pub policy_id: String,
    pub expected_revision: String,
    pub previous_clearance: String,
    pub proposed_clearance: Classification,
}

/// Evaluate an approved mapping for a stored policy. The change still requires
/// the existing policy activation workflow and a current revision guard.
pub fn plan_classification_upgrade(
    policy: &Value,
    approved_mapping: &BTreeMap<String, String>,
    registry: &ClassificationRegistry,
) -> Result<ClassificationUpgrade, StoreError> {
    let policy_id = text(policy, "id");
    if policy_id.is_empty() || field(policy, "resource").trim().is_empty() {
        return Err(refused("classification upgrade requires a stored policy"));
    }
    let previous_clearance = text(policy, "required_clearance");
    let proposed_clearance = migrate_label(&previous_clearance, approved_mapping, registry)?;
    Ok(ClassificationUpgrade {
        policy_id,
        expected_revision: policy_revision(policy).to_owned(),
        previous_clearance,
        proposed_clearance,
    })
}

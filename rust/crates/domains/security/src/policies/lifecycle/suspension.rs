//! Validate an explicit, signed authority transition and keep suspended Books closed.

use serde::Deserialize;
use vimbai_store::{read::refused, StoreError};

use crate::policies::versioning::epoch::validate_revision;

#[derive(Clone, Deserialize, Eq, PartialEq)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Transition {
    Suspend,
    Resume,
    Rollback { target_revision: String },
}

impl Transition {
    pub(crate) fn validate(&self) -> Result<(), StoreError> {
        if let Self::Rollback { target_revision } = self {
            validate_revision(target_revision)?;
        }
        Ok(())
    }

    pub(crate) fn suspended(&self) -> bool {
        matches!(self, Self::Suspend)
    }
}

pub(crate) fn require_active(transition: Option<&Transition>) -> Result<(), StoreError> {
    if transition.is_some_and(Transition::suspended) {
        return Err(StoreError::Forbidden(
            "security.policy.authority_suspended".into(),
        ));
    }
    Ok(())
}

pub(crate) fn require_matching_state(
    next: &Transition,
    suspended: bool,
    current_configuration: &str,
    next_configuration: &str,
) -> Result<(), StoreError> {
    let allowed = match next {
        Transition::Suspend => !suspended && current_configuration == next_configuration,
        Transition::Resume => suspended && current_configuration == next_configuration,
        Transition::Rollback { .. } => !suspended,
    };
    if !allowed {
        return Err(refused("security.policy.invalid_lifecycle_transition"));
    }
    Ok(())
}

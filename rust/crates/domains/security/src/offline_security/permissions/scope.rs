//! Bind an offline grant to one Book, actor, device and set of operations.

use std::collections::BTreeSet;

use serde::Deserialize;
use vimbai_store::StoreError;

use crate::{
    context::builder::SecurityContext, delegation::attenuation, foundation::validation::identifier,
    key_policy::security_domains::KeyDomain,
};

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd)]
pub enum JournalOperation {
    #[serde(rename = "journal:post")]
    Post,
    #[serde(rename = "journal:reverse")]
    Reverse,
}

impl JournalOperation {
    pub fn permission(self) -> &'static str {
        match self {
            Self::Post => "journal:post",
            Self::Reverse => "journal:reverse",
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct LeaseScope {
    pub(super) book_id: String,
    pub(super) organisation_id: Option<String>,
    pub(super) actor_id: String,
    pub(super) device_id: String,
    operations: Vec<JournalOperation>,
}

impl LeaseScope {
    pub(super) fn require_matching_admission(
        &self,
        context: &SecurityContext,
        device: &str,
    ) -> Result<(), StoreError> {
        if self.book_id != context.scope().book_id
            || self.organisation_id.as_deref() != context.organisation().id()
            || self.actor_id != context.actor().id()
            || self.device_id != device
            || identifier(device).is_err()
        {
            return Err(StoreError::Forbidden(
                "offline lease is outside the verified actor, Book or device scope".into(),
            ));
        }
        Ok(())
    }

    pub(super) fn validate_operations(
        &self,
        allowed: &BTreeSet<JournalOperation>,
    ) -> Result<(), StoreError> {
        let domain = KeyDomain::new(self.book_id.clone(), self.organisation_id.clone())?;
        attenuation::require_operation_subset(
            &domain,
            &self.device_id,
            self.operations
                .iter()
                .map(|operation| operation.permission().to_owned()),
            allowed
                .iter()
                .map(|operation| operation.permission().to_owned()),
        )
    }

    pub(super) fn permits(&self, operation: JournalOperation) -> bool {
        self.operations.contains(&operation)
    }
}

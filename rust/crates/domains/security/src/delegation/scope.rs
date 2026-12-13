//! Match delegated scopes by exact Book, organisation, device and operations.

use std::collections::BTreeSet;

use vimbai_store::{read::refused, StoreError};

use crate::{foundation::validation::identifier, key_policy::security_domains::KeyDomain};

#[derive(Clone)]
pub struct DelegationScope {
    domain: KeyDomain,
    device_id: Option<String>,
    operations: BTreeSet<String>,
}

impl DelegationScope {
    pub fn new(
        domain: KeyDomain,
        device_id: Option<String>,
        operations: Vec<String>,
    ) -> Result<Self, StoreError> {
        let invalid = || refused("invalid delegation scope");
        if device_id
            .as_ref()
            .is_some_and(|device| identifier(device).is_err())
        {
            return Err(invalid());
        }
        let count = operations.len();
        let operations: BTreeSet<_> = operations.into_iter().collect();
        if operations.is_empty()
            || operations.len() != count
            || operations.iter().any(|operation| {
                let Some((resource, action)) = operation.split_once(':') else {
                    return true;
                };
                [resource, action].iter().any(|field| {
                    field.is_empty()
                        || !field
                            .bytes()
                            .all(|byte| byte.is_ascii_alphanumeric() || b"_-".contains(&byte))
                })
            })
        {
            return Err(invalid());
        }
        Ok(Self {
            domain,
            device_id,
            operations,
        })
    }

    pub fn domain(&self) -> &KeyDomain {
        &self.domain
    }
    pub fn device_id(&self) -> Option<&str> {
        self.device_id.as_deref()
    }

    pub fn permits(&self, device: Option<&str>, operation: &str) -> bool {
        self.device_id()
            .is_none_or(|required| Some(required) == device)
            && self.operations.contains(operation)
    }

    pub(crate) fn contained_by(&self, parent: &Self) -> bool {
        self.domain == parent.domain
            && parent
                .device_id()
                .is_none_or(|required| Some(required) == self.device_id())
            && self.operations.is_subset(&parent.operations)
    }
}

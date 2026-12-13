//! Contain a compromised replica under signed Book policy and durable admission.

pub mod books;
pub mod devices;
mod evidence;
pub(crate) mod identities;
pub(crate) mod integrations;
mod model;
pub(crate) mod organisations;
mod policy;
mod release_requirements;
mod scope;
pub(crate) mod sessions;
pub(crate) mod transactions;

use std::collections::BTreeSet;

use serde::Deserialize;
use vimbai_store::StoreError;

use crate::context::builder::SecurityContext;

/// Contains targets only within the signed Book policy carrying this document.
#[derive(Default, Deserialize, Eq, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Containment {
    identities: BTreeSet<String>,
    sessions: BTreeSet<String>,
    transactions: BTreeSet<String>,
    integrations: BTreeSet<String>,
    suspended_organisation: Option<String>,
}

impl Containment {
    pub(crate) fn counts(&self) -> [usize; 5] {
        [
            self.identities.len(),
            self.sessions.len(),
            self.transactions.len(),
            self.integrations.len(),
            usize::from(self.suspended_organisation.is_some()),
        ]
    }

    pub(crate) fn validate(&self, owner: Option<&str>) -> Result<(), StoreError> {
        identities::validate(&self.identities)?;
        sessions::validate(&self.sessions)?;
        transactions::validate(&self.transactions)?;
        integrations::validate(&self.integrations)?;
        organisations::validate(self.suspended_organisation.as_deref(), owner)
    }

    pub(crate) fn require_context(&self, context: &SecurityContext) -> Result<(), StoreError> {
        self.require_actor(context.actor().id())?;
        sessions::require_admitted(&self.sessions, context)?;
        organisations::require_admitted(self.suspended_organisation.as_deref(), context)?;
        if let Some(device) = context.device() {
            self.require_integration(device.device_id())?;
        }
        Ok(())
    }

    pub(crate) fn require_actor(&self, actor: &str) -> Result<(), StoreError> {
        identities::require_admitted(&self.identities, actor)
    }

    pub(crate) fn require_command(&self, command: &[u8]) -> Result<(), StoreError> {
        transactions::require_admitted(&self.transactions, command)
    }

    pub(crate) fn require_integration(&self, peer: &str) -> Result<(), StoreError> {
        integrations::require_admitted(&self.integrations, peer)
    }
}

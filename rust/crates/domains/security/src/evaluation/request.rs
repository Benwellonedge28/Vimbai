//! Parse synthetic attributes for policy simulation.

use serde_json::Value;
use vimbai_store::{
    read::{flag, text},
    StoreError,
};

use super::conditions::network_restrictions;
use crate::{
    classification::registry::known_rank,
    policies::validation::{validate_flag, validate_words, words},
};

pub(super) struct SimulationFacts {
    pub(super) roles: Vec<String>,
    pub(super) clearance: String,
    pub(super) mfa: bool,
    pub(super) source_ip: String,
}

impl SimulationFacts {
    pub(super) fn from_payload(payload: &Value, strict: bool) -> Result<Self, StoreError> {
        let clearance = text(payload, "user_clearance");
        let source_ip = text(payload, "source_ip");
        if strict {
            known_rank(&clearance)?;
            validate_words(payload, "user_roles")?;
            validate_flag(payload, "mfa_verified")?;
            network_restrictions::validate_supplied_address(payload)?;
        }
        Ok(Self {
            roles: words(payload, "user_roles"),
            clearance,
            mfa: flag(payload, "mfa_verified"),
            source_ip,
        })
    }
}

// The executor builds this from the canonical operation and authoritative attributes.
use serde_json::Map;
use std::collections::BTreeSet;
use vimbai_rbac::Permission;

use crate::{
    context::{action::Action, resource::Resource},
    foundation::{capabilities, errors::SecurityError},
};

pub struct ProtectedRequest<'a> {
    pub(crate) resource: &'a Resource,
    pub(crate) action: &'a Action,
    pub(crate) permission: Permission,
    pub(crate) canonical_command: &'a [u8],
    pub(super) attributes: &'a Map<String, Value>,
    pub(super) decimal_fields: &'a BTreeSet<String>,
}

impl<'a> ProtectedRequest<'a> {
    pub fn from_executor(
        resource_type: &str,
        resource: &'a Resource,
        action: &'a Action,
        canonical_command: &'a [u8],
        attributes: &'a Map<String, Value>,
        decimal_fields: &'a BTreeSet<String>,
    ) -> Result<Self, SecurityError> {
        let permission = capabilities::exact_permission(resource_type, action.name())?;
        Ok(Self {
            resource,
            action,
            permission,
            canonical_command,
            attributes,
            decimal_fields,
        })
    }
}

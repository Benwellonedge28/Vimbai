//! Prevent widening any scope, quota, lifetime or redelegation boundary.

use vimbai_store::StoreError;

use super::{constraints::DelegationConstraints, scope::DelegationScope};

pub fn require_narrower(
    parent_scope: &DelegationScope,
    parent_limits: DelegationConstraints,
    child_scope: &DelegationScope,
    child_limits: DelegationConstraints,
) -> Result<(), StoreError> {
    if !child_scope.contained_by(parent_scope) || !child_limits.attenuated_by(parent_limits) {
        return Err(StoreError::Forbidden(
            "delegation would enlarge its issuer's authority".into(),
        ));
    }
    Ok(())
}

/// Apply the same exact-operation scope comparison to a direct offline lease.
pub(crate) fn require_operation_subset(
    domain: &crate::key_policy::security_domains::KeyDomain,
    device: &str,
    issued: impl IntoIterator<Item = String>,
    allowed: impl IntoIterator<Item = String>,
) -> Result<(), StoreError> {
    let granted = DelegationScope::new(
        domain.clone(),
        Some(device.to_owned()),
        issued.into_iter().collect(),
    )?;
    let trust = DelegationScope::new(
        domain.clone(),
        Some(device.to_owned()),
        allowed.into_iter().collect(),
    )?;
    if !granted.contained_by(&trust) {
        return Err(StoreError::Forbidden(
            "delegation contains operations outside the trusted policy".into(),
        ));
    }
    Ok(())
}

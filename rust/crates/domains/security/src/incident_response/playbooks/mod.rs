//! Specify observable evidence for each class of incident.

mod credential_compromise;
mod device_compromise;
mod key_compromise;
mod malicious_sync;
mod ransomware;
mod tenant_breach;

use super::{Category, Checkpoint};

pub(super) struct Playbook {
    pub(super) containment: &'static [Checkpoint],
    pub(super) remediation: &'static [Checkpoint],
    pub(super) recovery: &'static [Checkpoint],
}

pub(super) fn for_category(category: Category) -> &'static Playbook {
    match category {
        Category::CredentialCompromise => &credential_compromise::PLAN,
        Category::KeyCompromise => &key_compromise::PLAN,
        Category::DeviceCompromise => &device_compromise::PLAN,
        Category::TenantBreach => &tenant_breach::PLAN,
        Category::MaliciousSync => &malicious_sync::PLAN,
        Category::Ransomware => &ransomware::PLAN,
    }
}

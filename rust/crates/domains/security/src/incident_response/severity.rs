//! Derive minimum incident urgency from confirmed impact and response classification.

use serde::Serialize;

use super::Category;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    High,
    Critical,
}

pub(crate) fn minimum(category: Category) -> Severity {
    match category {
        Category::CredentialCompromise | Category::DeviceCompromise | Category::MaliciousSync => {
            Severity::High
        }
        Category::KeyCompromise | Category::TenantBreach | Category::Ransomware => {
            Severity::Critical
        }
    }
}

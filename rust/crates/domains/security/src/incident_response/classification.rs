//! Match a reported security incident to its applicable response plan.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    CredentialCompromise,
    KeyCompromise,
    DeviceCompromise,
    TenantBreach,
    MaliciousSync,
    Ransomware,
}

impl Category {
    /// Whether this incident has one Book-level boundary instead of one affected member.
    pub(crate) fn whole_book(self) -> bool {
        matches!(self, Self::TenantBreach | Self::Ransomware)
    }
}

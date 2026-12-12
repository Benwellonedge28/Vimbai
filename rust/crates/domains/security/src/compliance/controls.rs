//! Security controls and the implementation surface where they can be assessed.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Control {
    AuthenticationAssurance,
    AccessRevocation,
    TenantIsolation,
    AuditEvidence,
    LedgerIntegrity,
    BackupRestoration,
    IncidentRecovery,
    KeyCustody,
    DataMinimisation,
    MobileDataProtection,
    ReleaseIntegrity,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Surface {
    Access,
    Integrity,
    Continuity,
    Privacy,
    Mobile,
    Delivery,
}

impl Control {
    pub(crate) fn surface(self) -> Surface {
        use Control::*;
        match self {
            AuthenticationAssurance | AccessRevocation | TenantIsolation => Surface::Access,
            AuditEvidence | LedgerIntegrity | KeyCustody => Surface::Integrity,
            BackupRestoration | IncidentRecovery => Surface::Continuity,
            DataMinimisation => Surface::Privacy,
            MobileDataProtection => Surface::Mobile,
            ReleaseIntegrity => Surface::Delivery,
        }
    }
}

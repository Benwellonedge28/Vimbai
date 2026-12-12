//! Admit bounded verification without granting permission to publish any data.

use vimbai_store::{read::refused, StoreError};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RecoveryOperation {
    Seal,
    Verify,
    RestoreSqlite,
    RestorePostgres,
    PlanSqlite,
    PlanPostgres,
}

impl RecoveryOperation {
    pub fn parse(name: &str, has_output_path: bool) -> Result<Self, StoreError> {
        match (name, has_output_path) {
            ("seal", true) => Ok(Self::Seal),
            ("verify", false) => Ok(Self::Verify),
            ("restore", true) => Ok(Self::RestoreSqlite),
            ("restore-postgres", false) => Ok(Self::RestorePostgres),
            ("plan-sqlite", true) => Ok(Self::PlanSqlite),
            ("plan-postgres", false) => Ok(Self::PlanPostgres),
            _ => Err(refused("invalid recovery operation or output target")),
        }
    }
}

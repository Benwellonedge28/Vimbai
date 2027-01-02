//! The version of the contract another system speaks to the ledger in. Only an exact match is accepted; the nearest version is never
//! picked for them.

use crate::foundation::errors::LedgerError;
use crate::foundation::versions::{supported_contract, SchemaVersion};

pub fn agree(offered: &[u32]) -> Result<SchemaVersion, LedgerError> {
    offered
        .iter()
        .find_map(|one| supported_contract(SchemaVersion(*one)).ok())
        .ok_or_else(|| {
            LedgerError::UnsupportedVersion(
                offered
                    .iter()
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join(", "),
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shared_version_is_agreed_and_none_in_common_is_refused() {
        assert_eq!(agree(&[3, 1]), Ok(SchemaVersion(1)));
        assert!(agree(&[2, 3]).is_err());
        assert!(agree(&[]).is_err());
    }
}

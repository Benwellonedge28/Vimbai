//! Report recovery failures without revealing archive or record contents.

use vimbai_store::StoreError;

#[derive(Clone, Copy)]
pub(crate) enum RecoveryFailure {
    ReadbackMismatch,
    AuthorityExpired,
    UnauthorisedPublication,
}

impl RecoveryFailure {
    pub(crate) fn error(self) -> StoreError {
        match self {
            Self::ReadbackMismatch => StoreError::Conflict("recovery_readback_mismatch".into()),
            Self::AuthorityExpired => {
                StoreError::Conflict("recovery_authority_outside_validity".into())
            }
            Self::UnauthorisedPublication => {
                StoreError::Forbidden("recovery_publication_not_authorised".into())
            }
        }
    }
}

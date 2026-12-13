//! Apply the operator's configured recovery authorisation policy at publication.

use vimbai_store::StoreError;

use super::{
    authorisation::{self, ApprovedWindow, RequiredApproval},
    recovery_policy::PublicationTarget,
    restoration_verification::VerifiedRecovery,
};

pub enum PublicationPolicy<'a> {
    Operator,
    RequireIndependentApproval(RequiredApproval<'a>),
}

impl PublicationPolicy<'_> {
    pub(crate) fn admit(
        self,
        recovery: &VerifiedRecovery,
        destination: &PublicationTarget,
        now: u64,
    ) -> Result<Option<ApprovedWindow>, StoreError> {
        match self {
            Self::Operator => Ok(None),
            Self::RequireIndependentApproval(evidence) => {
                authorisation::verify(recovery, destination, evidence, now).map(Some)
            }
        }
    }
}

pub(crate) fn require_live_revision(
    context: &crate::context::builder::SecurityContext,
    authority: &crate::policies::registry::StoredAuthority,
    now: u64,
) -> Result<u64, StoreError> {
    let micros = i64::try_from(now)
        .ok()
        .and_then(|time| time.checked_mul(1_000_000))
        .ok_or_else(|| vimbai_store::read::refused("recovery policy time is out of range"))?;
    crate::transaction_security::commit::decision_freshness::require_fresh_authority(
        context, authority, micros,
    )?;
    Ok(authority.expires_at)
}

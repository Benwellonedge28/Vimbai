//! Verify a shared replica's lease and submission as one admission.

use vimbai_store::StoreError;

use crate::key_policy::security_domains::KeyDomain;

use super::{
    local_security_context::LocalSecurityContext,
    permissions::{
        lease::VerifiedLease, restrictions::LeaseRestrictions, verification::verify_lease,
    },
    time::trusted_time_contract::TrustedTimeWindow,
    transactions::{
        provisional_evidence::{verify_provisional, ProvisionalJournal},
        sequence_requirements::{SequenceAnchor, SequenceOutcome},
    },
};

pub struct ReplicaTrust<'a> {
    pub domain: &'a KeyDomain,
    pub device_id: &'a str,
    pub issuer_public_key: &'a [u8],
    pub device_public_key: &'a [u8],
    pub expected_revocation_epoch: &'a str,
    pub key_expiry: Option<u64>,
    pub restrictions: &'a LeaseRestrictions,
}

impl ReplicaTrust<'_> {
    pub(crate) fn verify_lease(
        &self,
        local: &LocalSecurityContext<'_>,
        envelope: &str,
        time: TrustedTimeWindow,
    ) -> Result<VerifiedLease, StoreError> {
        self.require_current_key(time)?;
        let lease = verify_lease(
            envelope,
            self.issuer_public_key,
            self.domain,
            local,
            self.device_id,
            self.restrictions,
            time,
        )?;
        self.require_retained_epoch(&lease)?;
        Ok(lease)
    }

    pub(crate) fn require_current_key(&self, time: TrustedTimeWindow) -> Result<(), StoreError> {
        if self
            .key_expiry
            .is_some_and(|expires| time.latest() >= expires)
        {
            return Err(StoreError::Forbidden(
                "offline verification key is no longer current".into(),
            ));
        }
        Ok(())
    }

    pub(crate) fn require_retained_epoch(&self, lease: &VerifiedLease) -> Result<(), StoreError> {
        crate::delegation::revocation::require_epoch(
            lease.revocation_epoch(),
            self.expected_revocation_epoch,
        )
    }
}

pub fn admit_replica_command(
    local: &LocalSecurityContext<'_>,
    trust: &ReplicaTrust<'_>,
    lease_envelope: &str,
    command_envelope: &str,
    time: TrustedTimeWindow,
    retained: Option<&SequenceAnchor>,
) -> Result<(VerifiedLease, ProvisionalJournal, SequenceOutcome), StoreError> {
    let lease = trust.verify_lease(local, lease_envelope, time)?;
    let (journal, sequence) = verify_provisional(
        command_envelope,
        trust.device_public_key,
        &lease,
        trust.restrictions,
        time,
        retained,
    )?;
    Ok((lease, journal, sequence))
}

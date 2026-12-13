//! Validity of an authenticated principal, without raw credentials or client assertions.

use crate::foundation::{errors::SecurityError, types::CredentialValidity};

use super::{actor::Actor, provenance::Provenance};

#[derive(Clone)]
pub struct AuthenticationEvidence {
    actor: Actor,
    provenance: Provenance,
    validity: CredentialValidity,
    mfa_verified: bool,
}

impl AuthenticationEvidence {
    /// For use by the trusted host after its verifier confirms the credential
    /// and account state. Use times from that verifier and its trusted clock.
    pub fn from_verified_identity(
        actor: Actor,
        provenance: Provenance,
        checked_at: i64,
        expires_at: i64,
    ) -> Result<Self, SecurityError> {
        let validity = CredentialValidity::new(checked_at, expires_at)?;
        Ok(Self {
            actor,
            provenance,
            validity,
            mfa_verified: false,
        })
    }

    /// Only the authentication authority may use this constructor after verifying the
    /// second factor for the same credential and actor.
    pub fn from_verified_mfa(
        actor: Actor,
        provenance: Provenance,
        checked_at: i64,
        expires_at: i64,
    ) -> Result<Self, SecurityError> {
        let mut evidence = Self::from_verified_identity(actor, provenance, checked_at, expires_at)?;
        evidence.mfa_verified = true;
        Ok(evidence)
    }

    pub(super) fn has_verified_mfa(&self) -> bool {
        self.mfa_verified
    }

    pub(super) fn expires_at(&self) -> i64 {
        self.validity.expires_at()
    }

    pub fn require_current(&self, now: i64) -> Result<(), SecurityError> {
        self.validity.require_current(now)
    }

    pub fn actor(&self) -> &Actor {
        &self.actor
    }

    pub fn provenance(&self) -> Provenance {
        self.provenance
    }
}

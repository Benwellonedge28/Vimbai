//! Compose verified identity and tenancy facts for the admitted request.

use vimbai_store::{journal_admission::JournalAdmissionFence, BookScope, StoreError};

use crate::foundation::errors::SecurityError;

use super::{
    actor::Actor, authentication_evidence::AuthenticationEvidence, book::Book,
    device_evidence::DeviceEvidence, network_evidence::NetworkEvidence, organisation::Organisation,
    provenance::Provenance, validation,
};

#[derive(Clone)]
pub struct SecurityContext {
    authentication: AuthenticationEvidence,
    book: Book,
    device: Option<DeviceEvidence>,
    network: Option<NetworkEvidence>,
    journal_admission: Option<JournalAdmissionFence>,
}

impl SecurityContext {
    /// Called by a host after its identity and tenancy checks succeed.
    pub fn from_admission(
        authentication: AuthenticationEvidence,
        book: Book,
        device: Option<DeviceEvidence>,
        network: Option<NetworkEvidence>,
        now: i64,
    ) -> Result<Self, SecurityError> {
        validation::require_actor_scope(&authentication, &book, now)?;
        Ok(Self {
            authentication,
            book,
            device,
            network,
            journal_admission: None,
        })
    }

    /// Attach the evidence captured by the verified hosted identity and tenancy authorities.
    pub fn with_journal_admission(
        mut self,
        admission: JournalAdmissionFence,
    ) -> Result<Self, StoreError> {
        admission.require_scope(self.scope())?;
        self.journal_admission = Some(admission);
        Ok(self)
    }

    pub(crate) fn journal_admission(&self) -> Option<&JournalAdmissionFence> {
        self.journal_admission.as_ref()
    }

    pub(super) fn authentication(&self) -> &AuthenticationEvidence {
        &self.authentication
    }

    pub fn actor(&self) -> &Actor {
        self.authentication.actor()
    }

    pub fn scope(&self) -> &BookScope {
        self.book.scope()
    }

    pub fn organisation(&self) -> &Organisation {
        self.book.organisation()
    }

    pub fn provenance(&self) -> Provenance {
        self.authentication.provenance()
    }

    pub(crate) fn expires_at(&self) -> i64 {
        self.authentication.expires_at()
    }

    pub fn has_verified_mfa(&self) -> bool {
        self.authentication.has_verified_mfa()
    }

    pub fn device(&self) -> Option<&DeviceEvidence> {
        self.device.as_ref()
    }

    pub fn network(&self) -> Option<NetworkEvidence> {
        self.network
    }

    /// Time-bound admission evidence. Active membership and revocation are
    /// separate authority checks and must be rebound under a protected write fence.
    pub fn require_current(&self, now: i64) -> Result<(), SecurityError> {
        self.authentication.require_current(now)
    }
}

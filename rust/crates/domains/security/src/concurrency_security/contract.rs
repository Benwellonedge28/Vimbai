//! Distinguish journal paths that require current durable admission from standalone use.

use vimbai_store::{journal_admission::JournalAdmissionFence, StoreError};

use crate::context::builder::SecurityContext;

use super::revocation_epoch;

#[derive(Clone, Copy)]
pub(crate) enum AdmissionRequirement {
    UseAvailable,
    RequireDurable,
}

impl AdmissionRequirement {
    pub(crate) fn evidence(
        self,
        context: &SecurityContext,
    ) -> Result<Option<&JournalAdmissionFence>, StoreError> {
        let admission = revocation_epoch::required_admission(context)?;
        if matches!(self, Self::RequireDurable) && admission.is_none() {
            return Err(StoreError::Forbidden(
                "security.commit.durable_admission_required".into(),
            ));
        }
        Ok(admission)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::{
        actor::Actor, authentication_evidence::AuthenticationEvidence, book::Book,
        organisation::Organisation, provenance::Provenance,
    };
    use vimbai_store::BookScope;

    #[test]
    fn standalone_provenance_cannot_bypass_the_shared_replica_fence() {
        let authentication = AuthenticationEvidence::from_verified_identity(
            Actor::from_identity("actor".into()).unwrap(),
            Provenance::LocalAuthentication,
            10,
            30,
        )
        .unwrap();
        let book = Book::from_tenancy(
            BookScope::new("actor", "book"),
            "book",
            Organisation::from_tenancy(None).unwrap(),
        )
        .unwrap();
        let context =
            SecurityContext::from_admission(authentication, book, None, None, 20).unwrap();
        assert!(AdmissionRequirement::UseAvailable
            .evidence(&context)
            .unwrap()
            .is_none());
        assert!(matches!(
            AdmissionRequirement::RequireDurable.evidence(&context),
            Err(StoreError::Forbidden(_))
        ));
    }
}

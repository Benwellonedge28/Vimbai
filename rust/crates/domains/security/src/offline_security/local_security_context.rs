//! Accept an offline security context only from local identity and trusted Book configuration.

use vimbai_store::{read::refused, StoreError};

use crate::{
    context::{builder::SecurityContext, provenance::Provenance},
    key_policy::security_domains::KeyDomain,
};

use super::{authority_model::OfflineAuthority, time::trusted_time_contract::TrustedTimeWindow};

pub struct LocalSecurityContext<'a> {
    context: &'a SecurityContext,
    authority: OfflineAuthority,
}

impl<'a> LocalSecurityContext<'a> {
    pub fn admit(
        context: &'a SecurityContext,
        domain: &KeyDomain,
        authority: OfflineAuthority,
        time: TrustedTimeWindow,
    ) -> Result<Self, StoreError> {
        domain.require_context(context)?;
        if context.provenance() != Provenance::LocalAuthentication {
            return Err(StoreError::Forbidden(
                "offline Book requires verified local authentication".into(),
            ));
        }
        let local = Self { context, authority };
        local.require_current(time)?;
        Ok(local)
    }

    pub(crate) fn require_current(&self, time: TrustedTimeWindow) -> Result<(), StoreError> {
        let earliest =
            i64::try_from(time.earliest()).map_err(|_| refused("invalid offline time"))?;
        let latest = i64::try_from(time.latest()).map_err(|_| refused("invalid offline time"))?;
        self.context
            .require_current(earliest)
            .and_then(|_| self.context.require_current(latest))
            .map_err(|_| {
                StoreError::Forbidden(
                    "offline authentication is outside the trusted time window".into(),
                )
            })
    }

    pub fn context(&self) -> &SecurityContext {
        self.context
    }

    pub fn require_authority(&self, required: OfflineAuthority) -> Result<(), StoreError> {
        if self.authority != required {
            return Err(StoreError::Forbidden(
                "Book has a different offline authority model".into(),
            ));
        }
        Ok(())
    }
}

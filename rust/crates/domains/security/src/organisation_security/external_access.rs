//! Classify a verified recipient relative to the Book's owning organisation.

use vimbai_store::StoreError;

use crate::{
    context::builder::SecurityContext,
    foundation::{results, validation::identifier},
};

pub(crate) fn require_sharing_scope(
    context: &SecurityContext,
    recipient_organisation: Option<&str>,
    allow_external: bool,
) -> Result<bool, StoreError> {
    if let Some(organisation) = recipient_organisation {
        identifier(organisation).map_err(results::invalid)?;
    }
    let internal =
        recipient_organisation.is_some() && recipient_organisation == context.organisation().id();
    if !internal && !allow_external {
        return Err(StoreError::Forbidden(
            "security.sharing.external_recipient".into(),
        ));
    }
    Ok(internal)
}

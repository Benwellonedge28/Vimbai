//! Require the admitted organisation and Book to match the evaluated authority.

use std::borrow::Cow;

use crate::{
    context::{builder::SecurityContext, policy_snapshot::PolicySnapshot},
    foundation::errors::SecurityError,
    organisation_security::isolation_requirements,
};

pub(in crate::evaluation) fn require_authority(
    context: &SecurityContext,
    organisation: Option<&str>,
    snapshot: &PolicySnapshot,
) -> Result<(), SecurityError> {
    snapshot.require_book(&context.scope().book_id)?;
    isolation_requirements::require_organisation(context, organisation)
}

/// An independent Book has a private platform-store namespace. Its snapshot
/// never shares the role or rule catalogue of an organisation.
pub(crate) fn authority_namespace<'a>(
    book_id: &str,
    organisation: Option<&'a str>,
) -> Cow<'a, str> {
    match organisation {
        Some(organisation) => Cow::Borrowed(organisation),
        None => Cow::Owned(format!("vimbai.book:{book_id}")),
    }
}

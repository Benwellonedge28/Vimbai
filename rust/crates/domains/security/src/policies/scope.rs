//! Match signed policy scope to trusted tenancy evidence.

use vimbai_store::StoreError;

use crate::{context::builder::SecurityContext, foundation::invariants};

pub(super) fn require_book(
    context: &SecurityContext,
    declared_book: &str,
    declared_organisation: Option<&str>,
) -> Result<(), StoreError> {
    invariants::require_scope(
        (declared_book, declared_organisation),
        (&context.scope().book_id, context.organisation().id()),
    )
    .map_err(|_| StoreError::Forbidden("authority snapshot is outside the admitted scope".into()))
}

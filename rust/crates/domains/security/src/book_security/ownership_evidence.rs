//! Require the same durable Book tenancy that the hosted transaction will recheck.

use vimbai_store::StoreError;

use crate::context::builder::SecurityContext;

pub(crate) fn require_current_book_binding(context: &SecurityContext) -> Result<(), StoreError> {
    let admission = context.journal_admission().ok_or_else(|| {
        StoreError::Forbidden("Book recovery requires durable tenancy evidence".into())
    })?;
    admission.require_ownership(context.scope(), context.organisation().id())
}

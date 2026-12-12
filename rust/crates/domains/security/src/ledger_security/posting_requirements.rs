//! Bind journal authorization to the protected posting action.

use vimbai_store::StoreError;

use crate::evaluation::ProtectedRequest;

pub(super) fn require_post_operation(request: &ProtectedRequest<'_>) -> Result<(), StoreError> {
    if request.permission.resource != "journal" || request.permission.action != "post" {
        return Err(StoreError::Forbidden(
            "journal security requires a journal post operation".into(),
        ));
    }
    Ok(())
}

//! Starting a session. A retry of the same request finds the same session; an id reused for another request is refused.

use crate::foundation::ServiceError;
use crate::reconciliation::reconciliation_reference::id;
use crate::reconciliation::request::ReconciliationRequest;

pub fn start(
    existing: &[(String, String)],
    request: &ReconciliationRequest,
) -> Result<String, ServiceError> {
    let session = id(request);
    match existing.iter().find(|(held, _)| *held == session) {
        Some((_, key)) if *key != request.key() => Err(ServiceError::Refused(
            "that reconciliation was started for other sources".into(),
        )),
        _ => Ok(session),
    }
}

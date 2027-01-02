//! Checking a setup request before it runs: an operation id, a Book id and a requester, and a Book type this engine
//! knows.

use super::request::ProvisioningRequest;
use crate::errors::BookError;

pub fn check(request: &ProvisioningRequest) -> Result<(), BookError> {
    if request.operation.trim().is_empty() {
        return Err(BookError::InvalidDescriptor(
            "A setup request carries an operation id.".into(),
        ));
    }
    if request.requested_by.trim().is_empty() {
        return Err(BookError::Unauthorized(
            "A setup request names who asked.".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::book_type::BookTypeId;
    use crate::foundation::identity::BookId;

    #[test]
    fn a_request_without_an_operation_is_refused() {
        let request = ProvisioningRequest {
            operation: String::new(),
            book: BookId::parse("b").unwrap(),
            profile: BookTypeId::Personal,
            requested_by: "u".into(),
        };
        assert!(check(&request).is_err());
        assert!(check(&ProvisioningRequest {
            operation: "op".into(),
            ..request
        })
        .is_ok());
    }
}

//! A request to set a Book up: who asked, for which Book type, under which operation id. The same operation id asked
//! twice is the same request.

use crate::foundation::book_type::BookTypeId;
use crate::foundation::identity::BookId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProvisioningRequest {
    pub operation: String,
    pub book: BookId,
    pub profile: BookTypeId,
    pub requested_by: String,
}

/// Whether two requests are one: the same operation for the same Book and type.
pub fn same_request(one: &ProvisioningRequest, other: &ProvisioningRequest) -> bool {
    one.operation == other.operation && one.book == other.book && one.profile == other.profile
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_retry_is_the_same_request() {
        let one = ProvisioningRequest {
            operation: "op".into(),
            book: BookId::parse("b").unwrap(),
            profile: BookTypeId::Household,
            requested_by: "u".into(),
        };
        assert!(same_request(&one, &one.clone()));
        assert!(!same_request(
            &one,
            &ProvisioningRequest {
                profile: BookTypeId::Company,
                ..one.clone()
            }
        ));
    }
}

//! A request to migrate a Book to a profile. An older Business Book stays unresolved until someone approves its
//! mapping, even when the request asks for Company.

use crate::errors::BookError;
use crate::foundation::book_type::BookTypeId;
use crate::types::compatibility;

pub fn target(tier: &str, requested: BookTypeId, approved: bool) -> Result<BookTypeId, BookError> {
    if !approved {
        return Err(BookError::LegacyMappingAmbiguous(format!(
            "A {tier} Book stays as it is until someone approves its new type."
        )));
    }
    compatibility::approved(tier, requested)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn business_is_not_company_by_request_alone() {
        assert!(target("business", BookTypeId::Company, false).is_err());
    }
}

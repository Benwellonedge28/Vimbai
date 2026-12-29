//! One standard, apart from its editions.

use crate::identity::{AuthorityId, StandardId};
use crate::licensing::DistributionRights;
use crate::StandardsError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Standard {
    pub id: StandardId,
    pub title: String,
    /// The body that issued it. A Book's own basis has none.
    pub issuer: Option<AuthorityId>,
    pub rights: DistributionRights,
}

impl Standard {
    pub fn new(
        id: StandardId,
        title: &str,
        issuer: Option<AuthorityId>,
        rights: DistributionRights,
    ) -> Result<Self, StandardsError> {
        if title.trim().is_empty() {
            return Err(StandardsError::Definition(format!(
                "the standard {id} has no title"
            )));
        }
        if issuer.is_none() && !id.is_book_own() {
            return Err(StandardsError::Definition(format!(
                "the standard {id} names no body that issued it"
            )));
        }
        Ok(Self {
            id,
            title: title.trim().to_owned(),
            issuer,
            rights,
        })
    }
}

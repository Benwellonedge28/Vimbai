//! A piece of evidence by its owner, its id and its exact revision. A pointer missing any of the three resolves to nothing.

use crate::foundation::ServiceError;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EvidenceRef {
    pub owner: String,
    pub id: String,
    pub revision: u64,
}

impl EvidenceRef {
    pub fn new(owner: &str, id: &str, revision: u64) -> Result<Self, ServiceError> {
        if owner.trim().is_empty() || id.trim().is_empty() || revision == 0 {
            return Err(ServiceError::InvalidReference(
                "evidence needs its owner, its id and its revision".into(),
            ));
        }
        Ok(Self {
            owner: owner.to_owned(),
            id: id.to_owned(),
            revision,
        })
    }
}

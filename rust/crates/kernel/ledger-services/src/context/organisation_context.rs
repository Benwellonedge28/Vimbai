//! The organisation a Book belongs to, by stable id and edition. Membership of the organisation is never inferred from access to
//! one of its Books.

use vimbai_ledger_core::foundation::identifiers::OrganisationId;

use crate::foundation::ServiceError;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct OrganisationContext {
    pub id: OrganisationId,
    pub caption: String,
    pub edition: u64,
    /// What the organisation's own check said of the caller, when it said anything.
    pub member: Option<bool>,
}

impl OrganisationContext {
    pub fn new(id: &str, caption: &str, edition: u64) -> Result<Self, ServiceError> {
        Ok(Self {
            id: OrganisationId::new(id)?,
            caption: caption.to_owned(),
            edition,
            member: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_organisations_with_one_caption_keep_their_ids_and_editions() {
        let one = OrganisationContext::new("O1", "Org", 1).unwrap();
        let two = OrganisationContext::new("O2", "Org", 2).unwrap();
        assert_ne!(one.id, two.id);
        assert_eq!(one.member, None, "membership is never assumed");
    }
}

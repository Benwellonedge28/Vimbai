//! A reference to the organisation a Book belongs to, at the edition Tenancy holds. A Book's own description naming
//! an organisation is not that reference.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrganisationReference {
    pub organisation: String,
    pub edition: u32,
}

/// The organisation to use: Tenancy's reference, whatever the description says.
pub fn organisation(
    reference: Option<&OrganisationReference>,
    _description_says: Option<&str>,
) -> Option<String> {
    reference.map(|one| one.organisation.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_description_does_not_make_the_reference() {
        assert_eq!(organisation(None, Some("coop")), None);
        let tenancy = OrganisationReference {
            organisation: "coop".into(),
            edition: 3,
        };
        assert_eq!(
            organisation(Some(&tenancy), Some("bank")),
            Some("coop".into())
        );
    }
}

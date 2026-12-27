//! The issuer.

use super::AuthorityType;
use crate::CurrencyError;

/// Two issuers with one name and different kinds are two issuers.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct AuthorityReference {
    name: String,
    kind: AuthorityType,
}

impl AuthorityReference {
    pub fn new(name: &str, kind: AuthorityType) -> Result<Self, CurrencyError> {
        let name = name.trim().to_owned();
        if name.is_empty() {
            return Err(CurrencyError::InvalidDefinition("an issuer".into()));
        }
        Ok(Self { name, kind })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn kind(&self) -> AuthorityType {
        self.kind
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_name_with_two_kinds_is_two_issuers() {
        let public = AuthorityReference::new("Reserve Bank", AuthorityType::CentralBank);
        let private = AuthorityReference::new("Reserve Bank", AuthorityType::PrivateIssuer);
        assert_ne!(public.expect("an issuer"), private.expect("an issuer"));
        assert!(AuthorityReference::new(" ", AuthorityType::CentralBank).is_err());
    }
}

//! Who keeps a list of places.

use std::fmt;

use crate::JurisdictionError;

/// Lower-case words joined by dots, such as `vimbai`, `historical` or `organisation`. The list is open.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct JurisdictionNamespace(String);

impl JurisdictionNamespace {
    /// Vimbai's own list of countries and territories, the one that comes with the program.
    pub const VIMBAI: &'static str = "vimbai";
    /// A place a business keeps for itself, such as a sales region.
    pub const ORGANISATION: &'static str = "organisation";
    pub const PRIVATE: &'static str = "private";
    pub const CUSTOM: &'static str = "custom";

    pub fn new(text: &str) -> Result<Self, JurisdictionError> {
        vimbai_common::foundation::Name::new(text)
            .map(|name| Self(name.as_str().to_owned()))
            .map_err(|_| JurisdictionError::unreadable("a namespace of places", text))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether a place in this list can be a place where public law is made. A business that writes down a place of its own does
    /// not make a country by doing so.
    pub fn can_hold_public_authority(&self) -> bool {
        let first = self.0.split('.').next().unwrap_or_default();
        ![Self::ORGANISATION, Self::PRIVATE, Self::CUSTOM].contains(&first)
    }
}

impl fmt::Display for JurisdictionNamespace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_a_business_writes_down_holds_no_public_authority() {
        let held = |text: &str| {
            JurisdictionNamespace::new(text)
                .expect("a namespace")
                .can_hold_public_authority()
        };
        assert!(held("vimbai"));
        assert!(held("historical"));
        assert!(!held("organisation"));
        assert!(!held("custom.sales"));
        assert!(!held("private"));
        assert!(JurisdictionNamespace::new("Vimbai").is_err());
    }
}

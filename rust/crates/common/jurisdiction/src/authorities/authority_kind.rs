//! What an authority does.

use std::fmt;

use crate::JurisdictionError;

/// The work of an authority, as section 22 lists it. One body may do several.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AuthorityKind {
    Government,
    CentralBank,
    Revenue,
    Customs,
    Securities,
    Insurance,
    Pension,
    Competition,
    DataProtection,
    Environmental,
    Labour,
    CorporateRegistrar,
    Standards,
    Court,
    Tribunal,
    Municipal,
}

impl AuthorityKind {
    pub const ALL: [Self; 16] = [
        Self::Government,
        Self::CentralBank,
        Self::Revenue,
        Self::Customs,
        Self::Securities,
        Self::Insurance,
        Self::Pension,
        Self::Competition,
        Self::DataProtection,
        Self::Environmental,
        Self::Labour,
        Self::CorporateRegistrar,
        Self::Standards,
        Self::Court,
        Self::Tribunal,
        Self::Municipal,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Government => "government",
            Self::CentralBank => "central_bank",
            Self::Revenue => "revenue",
            Self::Customs => "customs",
            Self::Securities => "securities",
            Self::Insurance => "insurance",
            Self::Pension => "pension",
            Self::Competition => "competition",
            Self::DataProtection => "data_protection",
            Self::Environmental => "environmental",
            Self::Labour => "labour",
            Self::CorporateRegistrar => "corporate_registrar",
            Self::Standards => "standards",
            Self::Court => "court",
            Self::Tribunal => "tribunal",
            Self::Municipal => "municipal",
        }
    }

    pub fn read(text: &str) -> Result<Self, JurisdictionError> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.name() == text.trim())
            .ok_or_else(|| JurisdictionError::unreadable("the work of an authority", text))
    }
}

impl fmt::Display for AuthorityKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

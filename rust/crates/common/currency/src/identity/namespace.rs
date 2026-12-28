//! Who says that a currency exists.

use std::fmt;

use crate::CurrencyError;

/// Lower-case words joined by dots, such as `iso4217`, `historical` or `book`. The list is open: anybody may have one.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CurrencyNamespace(String);

impl CurrencyNamespace {
    pub const ISO: &'static str = "iso4217";
    pub const HISTORICAL: &'static str = "historical";
    /// Money that one Book defines for itself.
    pub const BOOK: &'static str = "book";

    /// Tokens and the money of networks.
    pub const DIGITAL: &'static str = "digital";
    /// Money a group of people keeps among themselves.
    pub const COMMUNITY: &'static str = "community";

    pub fn new(text: &str) -> Result<Self, CurrencyError> {
        vimbai_common::foundation::Name::new(text)
            .map(|name| Self(name.as_str().to_owned()))
            .map_err(|_| CurrencyError::InvalidIdentifier(format!("{text:?}")))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for CurrencyNamespace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

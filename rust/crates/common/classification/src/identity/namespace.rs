//! Who keeps a scheme.

use std::fmt;

use crate::ClassificationError;

/// Lower-case words joined by dots, such as `un`, `vimbai` or `book.b1`. A scheme a Book keeps for itself is under `book`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NamespaceId(String);

impl NamespaceId {
    pub const BOOK: &'static str = "book";

    pub fn new(text: &str) -> Result<Self, ClassificationError> {
        vimbai_common::foundation::Name::new(text)
            .map(|name| Self(name.as_str().to_owned()))
            .map_err(|_| ClassificationError::unreadable("a namespace of schemes", text))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether a Book keeps the scheme for itself, so that it is official nowhere else.
    pub fn is_book(&self) -> bool {
        self.0.split('.').next() == Some(Self::BOOK)
    }
}

impl fmt::Display for NamespaceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

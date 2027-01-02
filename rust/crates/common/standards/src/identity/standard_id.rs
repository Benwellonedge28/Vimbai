//! A standard, such as `ifrs/ifrs-for-smes`. The identity stays when the title changes.

use std::fmt;

use crate::identity::key;
use crate::StandardsError;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StandardId {
    namespace: String,
    key: String,
}

impl StandardId {
    pub fn read(text: &str) -> Result<Self, StandardsError> {
        let (namespace, rest) = text
            .split_once('/')
            .ok_or_else(|| StandardsError::Unreadable {
                what: "a standard written like ifrs/ifrs-for-smes",
                said: text.to_owned(),
            })?;
        Ok(Self {
            namespace: key(namespace, "a namespace")?,
            key: key(rest, "a standard's key")?,
        })
    }

    pub fn namespace(&self) -> &str {
        &self.namespace
    }

    /// A standard a Book states for itself, such as its own cash basis, which no public body issued.
    pub fn is_book_own(&self) -> bool {
        self.namespace == "book"
    }
}

impl fmt::Display for StandardId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.namespace, self.key)
    }
}

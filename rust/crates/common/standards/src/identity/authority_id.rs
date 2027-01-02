//! A body that issues or adopts standards, such as `ifrs/iasb`.

use std::fmt;

use crate::identity::key;
use crate::StandardsError;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AuthorityId {
    namespace: String,
    key: String,
}

impl AuthorityId {
    pub fn read(text: &str) -> Result<Self, StandardsError> {
        let (namespace, rest) = text
            .split_once('/')
            .ok_or_else(|| StandardsError::Unreadable {
                what: "a body written like ifrs/iasb",
                said: text.to_owned(),
            })?;
        Ok(Self {
            namespace: key(namespace, "a namespace")?,
            key: key(rest, "a body's key")?,
        })
    }

    pub fn namespace(&self) -> &str {
        &self.namespace
    }
}

impl fmt::Display for AuthorityId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.namespace, self.key)
    }
}

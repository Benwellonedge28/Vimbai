//! Whose event it is and who produced it. A producer's own numbers mean something only inside its namespace.

use std::fmt;

use crate::EventError;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EventNamespace {
    scope: String,
    producer: String,
}

impl EventNamespace {
    /// `scope` is the Book; `producer` is what wrote the event down, such as a person or a till.
    pub fn new(scope: &str, producer: &str) -> Result<Self, EventError> {
        let (scope, producer) = (scope.trim(), producer.trim());
        let plain = |text: &str| !text.is_empty() && !text.contains('/');
        if !plain(scope) || !plain(producer) {
            return Err(EventError::Unreadable {
                what: "a Book and a producer",
                said: format!("{scope}/{producer}"),
            });
        }
        Ok(Self {
            scope: scope.to_owned(),
            producer: producer.to_owned(),
        })
    }

    pub fn scope(&self) -> &str {
        &self.scope
    }

    pub fn producer(&self) -> &str {
        &self.producer
    }
}

impl fmt::Display for EventNamespace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.scope, self.producer)
    }
}

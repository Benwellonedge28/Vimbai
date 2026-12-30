//! An event, known by its namespace and the producer's own reference for it.

use std::fmt;

use crate::identity::EventNamespace;
use crate::EventError;

/// Two Books whose producers both number an event 8 have two events. A label or an amount they share never makes them one.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EventId {
    namespace: EventNamespace,
    source: String,
}

impl EventId {
    pub fn new(namespace: EventNamespace, source: &str) -> Result<Self, EventError> {
        let source = source.trim();
        if source.is_empty() || source.contains('/') {
            return Err(EventError::Unreadable {
                what: "a reference for the event",
                said: source.to_owned(),
            });
        }
        Ok(Self {
            namespace,
            source: source.to_owned(),
        })
    }

    pub fn namespace(&self) -> &EventNamespace {
        &self.namespace
    }

    pub fn scope(&self) -> &str {
        self.namespace.scope()
    }

    pub fn source(&self) -> &str {
        &self.source
    }
}

impl fmt::Display for EventId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.namespace, self.source)
    }
}

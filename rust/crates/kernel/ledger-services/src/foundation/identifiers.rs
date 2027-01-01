//! Identities a service handles, each in its own namespace. An operation, an attempt at it, the durable effect it had and the trace
//! a diagnostic follows can share the same text and are still four different things; nothing here lets one stand for another.

use crate::foundation::errors::ServiceError;

/// The namespaces an identity can belong to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Namespace {
    /// What the caller asked for, the same however many times it is tried.
    Operation,
    /// One try at an operation.
    Attempt,
    /// What a store says it durably wrote.
    Effect,
    /// A trace for diagnosis only. It proves nothing.
    Trace,
    /// A snapshot a read was made at.
    Snapshot,
    /// A continuation of a read that was cut.
    Cursor,
}

impl Namespace {
    pub fn word(self) -> &'static str {
        match self {
            Self::Operation => "operation",
            Self::Attempt => "attempt",
            Self::Effect => "effect",
            Self::Trace => "trace",
            Self::Snapshot => "snapshot",
            Self::Cursor => "cursor",
        }
    }

    pub fn of(word: &str) -> Option<Self> {
        [
            Self::Operation,
            Self::Attempt,
            Self::Effect,
            Self::Trace,
            Self::Snapshot,
            Self::Cursor,
        ]
        .into_iter()
        .find(|namespace| namespace.word() == word)
    }
}

/// An identity and the namespace it belongs to.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TypedId {
    pub namespace: Namespace,
    pub text: String,
}

impl TypedId {
    pub fn new(namespace: Namespace, text: &str) -> Result<Self, ServiceError> {
        if text.trim().is_empty()
            || text.trim() != text
            || text.contains(':') && text.starts_with(namespace.word())
        {
            return Err(ServiceError::InvalidReference(text.to_owned()));
        }
        Ok(Self {
            namespace,
            text: text.to_owned(),
        })
    }

    /// `namespace:text`, which reads back to the same identity.
    pub fn written(&self) -> String {
        format!("{}:{}", self.namespace.word(), self.text)
    }

    pub fn read(written: &str) -> Result<Self, ServiceError> {
        let (word, text) = written
            .split_once(':')
            .ok_or_else(|| ServiceError::InvalidReference(written.to_owned()))?;
        let namespace = Namespace::of(word)
            .ok_or_else(|| ServiceError::InvalidReference(written.to_owned()))?;
        Self::new(namespace, text)
    }

    /// Whether this identity may stand as evidence that something was written. Only a store's effect may.
    pub fn proves_an_effect(&self) -> bool {
        self.namespace == Namespace::Effect
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_operation_and_an_attempt_sharing_text_round_trip_as_two_references() {
        let operation = TypedId::new(Namespace::Operation, "X").unwrap();
        let attempt = TypedId::new(Namespace::Attempt, "X").unwrap();
        assert_ne!(operation, attempt);
        assert_eq!(TypedId::read(&operation.written()).unwrap(), operation);
        assert_eq!(TypedId::read(&attempt.written()).unwrap(), attempt);
        assert!(!TypedId::new(Namespace::Trace, "X")
            .unwrap()
            .proves_an_effect());
        assert!(
            TypedId::read("X").is_err(),
            "a bare text names no namespace"
        );
    }
}

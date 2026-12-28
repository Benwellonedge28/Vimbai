//! Where a key belongs.

use serde::{Deserialize, Serialize};

use super::validate_key;
use crate::errors::RepresentationError;
use crate::foundation::Name;

/// The kind of thing named, and the place its keys are unique in, such as one Book. No scope means unique everywhere.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "Written")]
pub struct Namespace {
    kind: Name,
    #[serde(skip_serializing_if = "Option::is_none")]
    scope: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Written {
    kind: Name,
    #[serde(default)]
    scope: Option<String>,
}

impl TryFrom<Written> for Namespace {
    type Error = RepresentationError;

    fn try_from(written: Written) -> Result<Self, Self::Error> {
        match written.scope {
            Some(scope) => Namespace::within(written.kind, &scope),
            None => Ok(Namespace::everywhere(written.kind)),
        }
    }
}

impl Namespace {
    pub fn everywhere(kind: Name) -> Self {
        Namespace { kind, scope: None }
    }

    pub fn within(kind: Name, scope: &str) -> Result<Self, RepresentationError> {
        validate_key(scope)?;
        Ok(Namespace {
            kind,
            scope: Some(scope.to_string()),
        })
    }

    pub fn kind(&self) -> &Name {
        &self.kind
    }

    pub fn scope(&self) -> Option<&str> {
        self.scope.as_deref()
    }
}

//! What a scheme is.

use crate::identity::SchemeRevisionId;
use crate::ClassificationError;

/// How the categories of a scheme stand to each other.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Structure {
    /// Categories side by side, none broader than another.
    Flat,
    /// Each category has at most one broader one.
    Tree,
    /// A category may have several broader ones, as long as none is broader than itself.
    Graph,
}

impl Structure {
    pub fn name(self) -> &'static str {
        match self {
            Self::Flat => "flat",
            Self::Tree => "tree",
            Self::Graph => "graph",
        }
    }
}

/// One edition of a scheme: its name, its structure, its source, and whether that source has been checked. Categories of a scheme
/// whose source is not checked can be read but not relied on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClassificationScheme {
    revision: SchemeRevisionId,
    name: String,
    structure: Structure,
    source: String,
    verified: bool,
}

impl ClassificationScheme {
    pub fn new(
        revision: SchemeRevisionId,
        name: &str,
        structure: Structure,
        source: &str,
    ) -> Result<Self, ClassificationError> {
        let (name, source) = (name.trim(), source.trim());
        if name.is_empty() || name.len() > 256 || name.chars().any(char::is_control) {
            return Err(ClassificationError::unreadable(
                "the name of a scheme",
                name,
            ));
        }
        if source.is_empty() || source.len() > 512 || source.chars().any(char::is_control) {
            return Err(ClassificationError::unreadable(
                "the source of a scheme",
                source,
            ));
        }
        Ok(Self {
            revision,
            name: name.to_owned(),
            structure,
            source: source.to_owned(),
            verified: false,
        })
    }

    /// The source has been checked against the authority that publishes it, or the scheme is a Book's own.
    #[must_use]
    pub fn verified(mut self) -> Self {
        self.verified = true;
        self
    }

    pub fn revision(&self) -> &SchemeRevisionId {
        &self.revision
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn structure(&self) -> Structure {
        self.structure
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn is_verified(&self) -> bool {
        self.verified
    }
}

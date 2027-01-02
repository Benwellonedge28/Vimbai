//! One subject in one category, for a time.

use std::fmt;

use crate::assignments::Period;
use crate::registry::ClassificationReference;
use crate::ClassificationError;

/// What is classified, as its owner names it, such as `account/4000`. Classification does not look inside it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SubjectReference(String);

impl SubjectReference {
    pub fn new(text: &str) -> Result<Self, ClassificationError> {
        let text = text.trim();
        if text.is_empty() || text.len() > 256 || text.chars().any(char::is_control) {
            return Err(ClassificationError::unreadable("a subject", text));
        }
        Ok(Self(text.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SubjectReference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Who said so.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AssignmentMethod {
    Official,
    Declared,
    Manual,
    Imported,
    RuleDerived,
    Mapped,
    /// Proposed, by Intelligence or anyone else. It is never taken as settled.
    Suggested,
    Reviewed,
}

impl AssignmentMethod {
    pub const ALL: [Self; 8] = [
        Self::Official,
        Self::Declared,
        Self::Manual,
        Self::Imported,
        Self::RuleDerived,
        Self::Mapped,
        Self::Suggested,
        Self::Reviewed,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Official => "official",
            Self::Declared => "declared",
            Self::Manual => "manual",
            Self::Imported => "imported",
            Self::RuleDerived => "rule_derived",
            Self::Mapped => "mapped",
            Self::Suggested => "suggested",
            Self::Reviewed => "reviewed",
        }
    }

    pub fn read(text: &str) -> Result<Self, ClassificationError> {
        Self::ALL
            .into_iter()
            .find(|one| one.name() == text.trim())
            .ok_or_else(|| ClassificationError::unreadable("a way of classifying", text))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ClassificationAssignment {
    pub subject: SubjectReference,
    pub reference: ClassificationReference,
    pub method: AssignmentMethod,
    pub period: Period,
}

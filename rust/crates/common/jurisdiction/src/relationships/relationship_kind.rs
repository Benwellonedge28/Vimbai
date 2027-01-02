//! The ways one place can stand to another.

use std::fmt;

use crate::JurisdictionError;

/// Read as "from *kind* to": `vimbai/zw` *member of* a union, a province *contains* a district.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RelationshipKind {
    Contains,
    Administers,
    DelegatesTo,
    MemberOf,
    /// Neither holds the other, and they share ground. It reads the same both ways.
    Overlaps,
    Recognises,
    Claims,
    /// The place took over from the other one. That the other came before is this, read the other way.
    Succeeds,
    /// It reads the same both ways.
    AssociatedWith,
    /// An area for one purpose, such as a tax area, lies within the other place.
    AppliesWithin,
    /// The place, which would otherwise hold the other, leaves it out.
    Excludes,
}

impl RelationshipKind {
    pub const ALL: [Self; 11] = [
        Self::Contains,
        Self::Administers,
        Self::DelegatesTo,
        Self::MemberOf,
        Self::Overlaps,
        Self::Recognises,
        Self::Claims,
        Self::Succeeds,
        Self::AssociatedWith,
        Self::AppliesWithin,
        Self::Excludes,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Contains => "contains",
            Self::Administers => "administers",
            Self::DelegatesTo => "delegates_to",
            Self::MemberOf => "member_of",
            Self::Overlaps => "overlaps",
            Self::Recognises => "recognises",
            Self::Claims => "claims",
            Self::Succeeds => "succeeds",
            Self::AssociatedWith => "associated_with",
            Self::AppliesWithin => "applies_within",
            Self::Excludes => "excludes",
        }
    }

    pub fn read(text: &str) -> Result<Self, JurisdictionError> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.name() == text.trim())
            .ok_or_else(|| JurisdictionError::unreadable("a relationship between places", text))
    }

    /// Whether the place on the other end holds this one, and in which direction: `Some(true)` when "to" holds "from".
    pub(crate) fn holding(self) -> Option<bool> {
        match self {
            Self::Contains => Some(false),
            Self::MemberOf | Self::AppliesWithin => Some(true),
            _ => None,
        }
    }

    /// Whether the relationship reads the same both ways.
    pub fn is_mutual(self) -> bool {
        matches!(self, Self::Overlaps | Self::AssociatedWith)
    }
}

impl fmt::Display for RelationshipKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

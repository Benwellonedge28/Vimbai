//! What a claimant says about a place.

use std::fmt;

use crate::JurisdictionError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RecognitionPosition {
    Recognises,
    DoesNotRecognise,
    /// The claimant says the place is its own.
    Claims,
    /// The claimant governs the place in fact, whatever others say.
    Administers,
    Disputes,
}

impl RecognitionPosition {
    pub const ALL: [Self; 5] = [
        Self::Recognises,
        Self::DoesNotRecognise,
        Self::Claims,
        Self::Administers,
        Self::Disputes,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Recognises => "recognises",
            Self::DoesNotRecognise => "does_not_recognise",
            Self::Claims => "claims",
            Self::Administers => "administers",
            Self::Disputes => "disputes",
        }
    }

    pub fn read(text: &str) -> Result<Self, JurisdictionError> {
        Self::ALL
            .into_iter()
            .find(|one| one.name() == text.trim())
            .ok_or_else(|| JurisdictionError::unreadable("a position on a place", text))
    }
}

impl fmt::Display for RecognitionPosition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

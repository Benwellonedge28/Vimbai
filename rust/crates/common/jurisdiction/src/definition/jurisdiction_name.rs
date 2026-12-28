//! What a place is called, in one language, for a time.

use super::super::temporal::EffectivePeriod;
use crate::JurisdictionError;

/// A name in a language, written as a tag such as `en` or `sn`, for the days it was the name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct JurisdictionName {
    language: String,
    text: String,
    period: EffectivePeriod,
}

impl JurisdictionName {
    pub fn new(
        language: &str,
        text: &str,
        period: EffectivePeriod,
    ) -> Result<Self, JurisdictionError> {
        let tag = language.trim();
        let readable_tag = (2..=35).contains(&tag.len())
            && tag
                .split('-')
                .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric()));
        if !readable_tag {
            return Err(JurisdictionError::unreadable("a language tag", language));
        }
        let name = text.trim();
        if name.is_empty() || name.len() > 256 || name.chars().any(char::is_control) {
            return Err(JurisdictionError::unreadable("the name of a place", text));
        }
        Ok(Self {
            language: tag.to_owned(),
            text: name.to_owned(),
            period,
        })
    }

    pub fn language(&self) -> &str {
        &self.language
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn period(&self) -> EffectivePeriod {
        self.period
    }
}

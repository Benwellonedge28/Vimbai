//! A language tag such as `fr`, `pt-PT` or `en-IN`.

use std::fmt;

use crate::InternationalisationError;

/// A language with an optional script and region, written in the usual case: `fr`, `zh-Hant`, `pt-BR`. Only these three parts are
/// read; a tag with more is refused rather than cut short.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LocaleId {
    language: String,
    script: Option<String>,
    region: Option<String>,
}

impl LocaleId {
    pub fn read(text: &str) -> Result<Self, InternationalisationError> {
        let refuse = || InternationalisationError::Unreadable {
            what: "a language tag like fr or pt-BR",
            said: text.to_owned(),
        };
        let mut parts = text.trim().split(['-', '_']);
        let language = parts.next().filter(|one| {
            (2..=3).contains(&one.len()) && one.chars().all(|c| c.is_ascii_alphabetic())
        });
        let language = language.ok_or_else(refuse)?.to_ascii_lowercase();
        let (mut script, mut region) = (None, None);
        for part in parts {
            if part.len() == 4
                && script.is_none()
                && region.is_none()
                && part.chars().all(|c| c.is_ascii_alphabetic())
            {
                let mut letters = part.to_ascii_lowercase();
                letters[..1].make_ascii_uppercase();
                script = Some(letters);
            } else if region.is_none()
                && ((part.len() == 2 && part.chars().all(|c| c.is_ascii_alphabetic()))
                    || (part.len() == 3 && part.chars().all(|c| c.is_ascii_digit())))
            {
                region = Some(part.to_ascii_uppercase());
            } else {
                return Err(refuse());
            }
        }
        Ok(Self {
            language,
            script,
            region,
        })
    }

    pub fn language(&self) -> &str {
        &self.language
    }

    pub fn script(&self) -> Option<&str> {
        self.script.as_deref()
    }

    pub fn region(&self) -> Option<&str> {
        self.region.as_deref()
    }

    /// The tag with its last part taken off: `pt-BR` gives `pt`, `zh-Hant-TW` gives `zh-Hant`, and `pt` gives none.
    pub fn shorter(&self) -> Option<Self> {
        if self.region.is_some() {
            Some(Self {
                region: None,
                ..self.clone()
            })
        } else if self.script.is_some() {
            Some(Self {
                script: None,
                ..self.clone()
            })
        } else {
            None
        }
    }
}

impl fmt::Display for LocaleId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.language)?;
        if let Some(script) = &self.script {
            write!(f, "-{script}")?;
        }
        if let Some(region) = &self.region {
            write!(f, "-{region}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tag_is_read_in_its_usual_case_and_a_longer_one_is_refused() {
        assert_eq!(LocaleId::read("PT_br").expect("a tag").to_string(), "pt-BR");
        assert_eq!(
            LocaleId::read("zh-hant-tw").expect("a tag").to_string(),
            "zh-Hant-TW"
        );
        assert_eq!(
            LocaleId::read("es-419").expect("a tag").region(),
            Some("419")
        );
        assert!(LocaleId::read("fr-FR-x-private").is_err());
        assert!(LocaleId::read("").is_err());
        assert!(LocaleId::read("french").is_err());
    }
}

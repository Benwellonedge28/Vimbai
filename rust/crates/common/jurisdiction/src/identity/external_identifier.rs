//! A code that somebody else gives a place.

use std::fmt;

use crate::JurisdictionError;

/// The list a code comes from, and its edition when one is named: `iso3166-1-alpha2`, or a national list of districts.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CodeScheme {
    name: String,
    edition: Option<String>,
}

impl CodeScheme {
    /// The two letters of ISO 3166-1, as Vimbai's own table writes them. Vimbai does not hold a copy of the standard.
    pub const ALPHA2: &'static str = "iso3166-1-alpha2";

    pub fn new(name: &str, edition: Option<&str>) -> Result<Self, JurisdictionError> {
        let name = super::key(name.trim(), "the name of a list of codes")?;
        let edition = match edition.map(str::trim) {
            None => None,
            Some(text)
                if !text.is_empty() && text.len() <= 64 && !text.chars().any(char::is_control) =>
            {
                Some(text.to_owned())
            }
            Some(text) => {
                return Err(JurisdictionError::unreadable(
                    "the edition of a list of codes",
                    text,
                ))
            }
        };
        Ok(Self { name, edition })
    }

    pub fn alpha2() -> Self {
        Self {
            name: Self::ALPHA2.to_owned(),
            edition: None,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn edition(&self) -> Option<&str> {
        self.edition.as_deref()
    }
}

impl fmt::Display for CodeScheme {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.edition {
            Some(edition) => write!(f, "{} {}", self.name, edition),
            None => f.write_str(&self.name),
        }
    }
}

/// A code exactly as its list writes it. `012` stays `012`; it is never read as the number 12. Letters are kept as written, so a
/// list that tells `ab` from `AB` keeps them apart.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ExternalIdentifier {
    scheme: CodeScheme,
    value: String,
}

impl ExternalIdentifier {
    pub fn new(scheme: CodeScheme, value: &str) -> Result<Self, JurisdictionError> {
        let fits = !value.is_empty()
            && value.len() <= 64
            && value == value.trim()
            && !value.chars().any(char::is_control);
        if !fits {
            return Err(JurisdictionError::unreadable("a code of a place", value));
        }
        Ok(Self {
            scheme,
            value: value.to_owned(),
        })
    }

    pub fn scheme(&self) -> &CodeScheme {
        &self.scheme
    }

    pub fn value(&self) -> &str {
        &self.value
    }
}

impl fmt::Display for ExternalIdentifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} in {}", self.value, self.scheme)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_leading_zero_is_part_of_the_code() {
        let scheme = CodeScheme::new("register-a", Some("S1")).expect("a scheme");
        let code = ExternalIdentifier::new(scheme.clone(), "012").expect("a code");
        assert_eq!(code.value(), "012");
        assert_ne!(code, ExternalIdentifier::new(scheme, "12").expect("a code"));
        assert_eq!(code.to_string(), "012 in register-a S1");
        for wrong in ["", " 012", "012 ", "0\n12"] {
            assert!(
                ExternalIdentifier::new(CodeScheme::alpha2(), wrong).is_err(),
                "{wrong:?}"
            );
        }
        assert!(CodeScheme::new("register-a", Some("")).is_err());
    }
}

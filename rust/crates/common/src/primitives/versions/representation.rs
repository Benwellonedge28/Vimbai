//! A version, and what it is a version of.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::errors::RepresentationError;
use crate::primitives::identifiers::{validate_key, Identifier};

/// How the version is written. Numbers are whole numbers, never decimals: 1.10 comes after 1.9.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", try_from = "WrittenNumber")]
pub enum VersionNumber {
    /// 1, 2, 3.
    Counter(u64),
    /// 1.4.2, first number most important.
    Dotted(Vec<u64>),
    /// A name with no order, such as a commit.
    Label(String),
}

/// A number as a file has it, before it is checked.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum WrittenNumber {
    Counter(u64),
    Dotted(Vec<u64>),
    Label(String),
}

impl TryFrom<WrittenNumber> for VersionNumber {
    type Error = RepresentationError;

    fn try_from(written: WrittenNumber) -> Result<Self, Self::Error> {
        match written {
            WrittenNumber::Counter(number) => Ok(VersionNumber::Counter(number)),
            WrittenNumber::Dotted(parts) if parts.len() < 2 => Err(RepresentationError::Malformed),
            WrittenNumber::Dotted(parts) => Ok(VersionNumber::Dotted(parts)),
            WrittenNumber::Label(label) => VersionNumber::label(&label),
        }
    }
}

impl VersionNumber {
    /// Two or more whole numbers joined by dots, without needless zeros in front.
    pub fn dotted(text: &str) -> Result<Self, RepresentationError> {
        let part = |part: &str| {
            let digits = !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
            if !digits {
                return Err(RepresentationError::Malformed);
            }
            if part.len() > 1 && part.starts_with('0') {
                return Err(RepresentationError::NonCanonical);
            }
            part.parse().map_err(|_| RepresentationError::Malformed)
        };
        let parts = text.split('.').map(part).collect::<Result<Vec<u64>, _>>()?;
        if parts.len() < 2 {
            return Err(RepresentationError::Malformed);
        }
        Ok(VersionNumber::Dotted(parts))
    }

    pub fn label(text: &str) -> Result<Self, RepresentationError> {
        validate_key(text)?;
        Ok(VersionNumber::Label(text.to_string()))
    }
}

impl fmt::Display for VersionNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VersionNumber::Counter(number) => write!(f, "{number}"),
            VersionNumber::Dotted(parts) => {
                let parts: Vec<String> = parts.iter().map(u64::to_string).collect();
                f.write_str(&parts.join("."))
            }
            VersionNumber::Label(label) => f.write_str(label),
        }
    }
}

/// Version 2 of one thing has nothing to do with version 2 of another.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Version {
    pub of: Identifier,
    pub number: VersionNumber,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dotted_version_is_read_one_way_only() {
        let read = VersionNumber::dotted;
        assert_eq!(read("1.10"), Ok(VersionNumber::Dotted(vec![1, 10])));
        assert_eq!(read("1.0.3").expect("a version").to_string(), "1.0.3");
        assert_eq!(read("1.01"), Err(RepresentationError::NonCanonical));
        for wrong in [
            "",
            "1",
            "1.",
            ".1",
            "1.+2",
            "1.2-rc",
            "1.99999999999999999999",
        ] {
            assert_eq!(read(wrong), Err(RepresentationError::Malformed), "{wrong}");
        }
    }

    #[test]
    fn a_version_in_a_file_is_checked_when_it_is_read() {
        let read = |text: &str| serde_json::from_str::<VersionNumber>(text);
        let version = VersionNumber::Dotted(vec![1, 10]);
        let text = serde_json::to_string(&version).expect("written");
        assert_eq!(text, r#"{"dotted":[1,10]}"#);
        assert_eq!(read(&text).expect("read"), version);
        for wrong in [
            r#"{"dotted":[1]}"#,
            r#"{"label":" "}"#,
            r#"{"counter":1.5}"#,
        ] {
            assert!(read(wrong).is_err(), "{wrong}");
        }
    }
}

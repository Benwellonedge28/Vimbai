//! What can go wrong in this crate, as types rather than sentences.
//!
//! Each family says what failed. It never carries the value that failed: an amount, an identifier or a secret must not reach
//! a log by way of an error. [`Located`] adds the name of the field when the caller knows it. Codes are fixed: other
//! programs read them, so a code is never reused or renamed. The English text is for a developer, not for a person using
//! the app.

/// Declare one family of failures: the type, its fixed codes, its categories and its developer text.
macro_rules! failure_family {
    ($(#[$note:meta])* $name:ident { $($(#[$about:meta])* $variant:ident = $code:literal, $category:ident, $text:literal;)+ }) => {
        $(#[$note])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum $name {
            $($(#[$about])* $variant,)+
        }

        impl $name {
            /// Every failure of this family.
            pub const ALL: &'static [Self] = &[$(Self::$variant,)+];

            /// The fixed code other programs read.
            pub fn code(self) -> &'static str {
                match self {
                    $(Self::$variant => $code,)+
                }
            }

            /// Which kind of failure this is.
            pub fn category(self) -> $crate::errors::Category {
                match self {
                    $(Self::$variant => $crate::errors::Category::$category,)+
                }
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(match self {
                    $(Self::$variant => $text,)+
                })
            }
        }

        impl std::error::Error for $name {}
    };
}

mod arithmetic;
mod compatibility;
mod conversion;
mod representation;
mod resource;
mod temporal;
mod validation;

use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

pub use arithmetic::ArithmeticError;
pub use compatibility::CompatibilityError;
pub use conversion::ConversionError;
pub use representation::RepresentationError;
pub use resource::ResourceError;
pub use temporal::TemporalError;
pub use validation::ValidationError;

/// The nine kinds of failure in section 14.1 of the design.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Category {
    InvalidRepresentation,
    MissingValue,
    IncompatibleValue,
    Arithmetic,
    Precision,
    Resource,
    Temporal,
    UnsupportedCapability,
    Compatibility,
}

/// Any failure of this crate, with the family that caused it kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CommonError {
    Arithmetic(ArithmeticError),
    Compatibility(CompatibilityError),
    Conversion(ConversionError),
    Representation(RepresentationError),
    Resource(ResourceError),
    Temporal(TemporalError),
    Validation(ValidationError),
}

macro_rules! each_family {
    ($self:expr, $error:ident => $answer:expr) => {
        match $self {
            CommonError::Arithmetic($error) => $answer,
            CommonError::Compatibility($error) => $answer,
            CommonError::Conversion($error) => $answer,
            CommonError::Representation($error) => $answer,
            CommonError::Resource($error) => $answer,
            CommonError::Temporal($error) => $answer,
            CommonError::Validation($error) => $answer,
        }
    };
}

macro_rules! joins_the_families {
    ($($family:ident($error:ident)),+) => {
        $(impl From<$error> for CommonError {
            fn from(error: $error) -> Self {
                CommonError::$family(error)
            }
        })+

        impl CommonError {
            /// Every failure this crate can report.
            pub fn all() -> impl Iterator<Item = CommonError> {
                std::iter::empty()$(.chain($error::ALL.iter().copied().map(CommonError::from)))+
            }
        }
    };
}

joins_the_families!(
    Arithmetic(ArithmeticError),
    Compatibility(CompatibilityError),
    Conversion(ConversionError),
    Representation(RepresentationError),
    Resource(ResourceError),
    Temporal(TemporalError),
    Validation(ValidationError)
);

impl CommonError {
    pub fn code(self) -> &'static str {
        each_family!(self, error => error.code())
    }

    pub fn category(self) -> Category {
        each_family!(self, error => error.category())
    }

    /// Read a code back. A code this version does not know is refused, never replaced by a similar one.
    pub fn from_code(code: &str) -> Result<Self, CompatibilityError> {
        Self::all()
            .find(|error| error.code() == code)
            .ok_or(CompatibilityError::UnknownCode)
    }

    /// Name the field that failed.
    pub fn at(self, field: FieldRef) -> Located {
        Located {
            error: self,
            field: Some(field),
        }
    }
}

impl fmt::Display for CommonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        each_family!(self, error => error.fmt(f))
    }
}

impl std::error::Error for CommonError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(each_family!(self, error => error))
    }
}

impl Serialize for CommonError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.code())
    }
}

impl<'de> Deserialize<'de> for CommonError {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let code = String::deserialize(deserializer)?;
        CommonError::from_code(&code).map_err(serde::de::Error::custom)
    }
}

/// The name of a field, such as `lines[3].amount`.
///
/// Only the characters a field name needs are accepted, and at most [`FieldRef::LONGEST`] of them, so that a value typed by
/// a person cannot be passed off as a name and end up in a log.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(transparent)]
pub struct FieldRef(String);

impl FieldRef {
    pub const LONGEST: usize = 128;

    pub fn new(name: &str) -> Result<Self, RepresentationError> {
        let starts_well = name.starts_with(|c: char| c.is_ascii_alphabetic());
        let plain = name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'[' | b']'));
        if starts_well && plain && name.len() <= Self::LONGEST {
            Ok(FieldRef(name.to_string()))
        } else {
            Err(RepresentationError::Malformed)
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl<'de> Deserialize<'de> for FieldRef {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let name = String::deserialize(deserializer)?;
        FieldRef::new(&name).map_err(serde::de::Error::custom)
    }
}

/// A failure and, when it is known, the field it belongs to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Located {
    #[serde(rename = "code")]
    pub error: CommonError,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<FieldRef>,
}

impl fmt::Display for Located {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.field {
            Some(field) => write!(f, "{}: {}", field.as_str(), self.error),
            None => self.error.fmt(f),
        }
    }
}

impl std::error::Error for Located {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.error)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::error::Error;

    use super::*;

    #[test]
    fn every_code_is_different_and_reads_back_as_itself() {
        let codes: Vec<&str> = CommonError::all().map(CommonError::code).collect();
        assert_eq!(codes.iter().collect::<BTreeSet<_>>().len(), codes.len());
        for error in CommonError::all() {
            assert_eq!(CommonError::from_code(error.code()), Ok(error));
            assert!(!error.to_string().is_empty());
        }
        assert_eq!(
            CommonError::from_code("arithmetic.something_new"),
            Err(CompatibilityError::UnknownCode)
        );
    }

    #[test]
    fn a_bad_amount_a_bad_scale_and_a_spent_budget_stay_apart() {
        let failures = [
            CommonError::from(RepresentationError::Malformed),
            CommonError::from(ConversionError::Unrepresentable),
            CommonError::from(ResourceError::MemoryExceeded),
        ];
        let categories = failures.map(CommonError::category);
        assert_eq!(
            categories,
            [
                Category::InvalidRepresentation,
                Category::Precision,
                Category::Resource
            ]
        );
    }

    #[test]
    fn a_located_failure_keeps_its_field_and_its_cause_when_written_and_read() {
        let field = FieldRef::new("lines[3].amount").expect("a field name");
        let malformed = CommonError::from(RepresentationError::Malformed).at(field.clone());
        let spent = CommonError::from(ResourceError::WorkExceeded).at(field);
        for (failure, code) in [
            (&malformed, "representation.malformed"),
            (&spent, "resource.work_exceeded"),
        ] {
            let written = serde_json::to_value(failure).expect("json");
            assert_eq!(
                written,
                serde_json::json!({ "code": code, "field": "lines[3].amount" })
            );
            assert_eq!(
                &serde_json::from_value::<Located>(written).expect("reads back"),
                failure
            );
        }
        let cause = malformed.source().and_then(Error::source).expect("a cause");
        assert_eq!(
            cause.downcast_ref::<RepresentationError>(),
            Some(&RepresentationError::Malformed)
        );
    }

    #[test]
    fn what_a_person_typed_cannot_pass_as_a_field_name() {
        for text in ["", "1234.56", "Jane Doe", "a@b.co", "pin=4821", "naïve"] {
            assert!(FieldRef::new(text).is_err(), "{text}");
        }
        assert!(FieldRef::new(&"a".repeat(FieldRef::LONGEST)).is_ok());
        assert!(FieldRef::new(&"a".repeat(FieldRef::LONGEST + 1)).is_err());
        assert!(serde_json::from_str::<FieldRef>("\"Jane Doe\"").is_err());
    }
}

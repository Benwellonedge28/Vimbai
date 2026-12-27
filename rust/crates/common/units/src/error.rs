//! What can be wrong with a unit or a quantity.

use std::fmt;

use vimbai_common::errors::CommonError;

#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum UnitError {
    UnknownUnit(String),
    /// More than one unit is written this way. Their identities are listed.
    AmbiguousUnit {
        text: String,
        units: Vec<String>,
    },
    InvalidIdentifier(String),
    /// Two units with one identity, or a new one that takes the sign of a unit everybody knows.
    Collision(String),
    InvalidDefinition(String),
    InvalidExpression(String),
    InvalidExponent,
    InvalidNumber(String),
    /// One cannot be turned into the other.
    Incompatible {
        from: String,
        to: String,
    },
    /// Whether 10 °C is a reading or a rise was not said.
    ReadingOrDifference(String),
    InvalidContext(String),
    InvalidPackage(String),
    /// What the package holds differs from one to the next, and it was not measured.
    ContentsNotMeasured(String),
    /// The unit is known, but not in this edition.
    UnknownEdition(String),
    Common(CommonError),
}

impl UnitError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::UnknownUnit(_) => "unit.unknown",
            Self::AmbiguousUnit { .. } => "unit.ambiguous",
            Self::InvalidIdentifier(_) => "unit.invalid_identifier",
            Self::Collision(_) => "unit.collision",
            Self::InvalidDefinition(_) => "unit.invalid_definition",
            Self::InvalidExpression(_) => "unit.invalid_expression",
            Self::InvalidExponent => "unit.invalid_exponent",
            Self::InvalidNumber(_) => "unit.invalid_number",
            Self::Incompatible { .. } => "unit.incompatible",
            Self::ReadingOrDifference(_) => "unit.reading_or_difference",
            Self::InvalidContext(_) => "unit.invalid_context",
            Self::InvalidPackage(_) => "unit.invalid_package",
            Self::ContentsNotMeasured(_) => "unit.contents_not_measured",
            Self::UnknownEdition(_) => "unit.unknown_edition",
            Self::Common(error) => error.code(),
        }
    }
}

impl fmt::Display for UnitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownUnit(text) => write!(f, "{text:?} is not a known unit"),
            Self::AmbiguousUnit { text, units } => {
                write!(f, "{text:?} can mean {}", units.join(" or "))
            }
            Self::InvalidIdentifier(text) => write!(f, "{text} is not a valid name"),
            Self::Collision(what) => write!(f, "{what} is already taken"),
            Self::InvalidDefinition(what) => write!(f, "{what} is not a valid unit"),
            Self::InvalidExpression(text) => write!(f, "{text:?} cannot be read as a unit"),
            Self::InvalidExponent => f.write_str("the power of a unit is too large"),
            Self::InvalidNumber(text) => write!(f, "{text:?} is not a number"),
            Self::Incompatible { from, to } => write!(
                f,
                "{from} cannot be turned into {to} without knowing more about what is measured"
            ),
            Self::ReadingOrDifference(unit) => write!(
                f,
                "it has to be said whether a figure in {unit} is a reading or a difference"
            ),
            Self::InvalidContext(why) => f.write_str(why),
            Self::InvalidPackage(what) => write!(f, "{what} is not a valid package"),
            Self::ContentsNotMeasured(name) => {
                write!(f, "what {name} holds was not measured")
            }
            Self::UnknownEdition(unit) => write!(f, "{unit} is not on record in this edition"),
            Self::Common(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for UnitError {}

impl From<CommonError> for UnitError {
    fn from(error: CommonError) -> Self {
        Self::Common(error)
    }
}

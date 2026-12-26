//! One value together with its kind.

use crate::errors::CompatibilityError;
use crate::monetary::representation::CurrencyAmount;
use crate::numeric::decimal::Decimal;
use crate::primitives::identifiers::Identifier;
use crate::temporal::{CivilDate, Instant};

/// The text "5", the number 5 and five dollars are three different values, and none turns into another.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypedValue {
    Boolean(bool),
    Number(Decimal),
    Amount(CurrencyAmount),
    Text(String),
    Date(CivilDate),
    Moment(Instant),
    Identifier(Identifier),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ValueKind {
    Boolean,
    Number,
    Amount,
    Text,
    Date,
    Moment,
    Identifier,
}

impl TypedValue {
    pub fn kind(&self) -> ValueKind {
        match self {
            TypedValue::Boolean(_) => ValueKind::Boolean,
            TypedValue::Number(_) => ValueKind::Number,
            TypedValue::Amount(_) => ValueKind::Amount,
            TypedValue::Text(_) => ValueKind::Text,
            TypedValue::Date(_) => ValueKind::Date,
            TypedValue::Moment(_) => ValueKind::Moment,
            TypedValue::Identifier(_) => ValueKind::Identifier,
        }
    }

    pub fn expect_kind(&self, kind: ValueKind) -> Result<&Self, CompatibilityError> {
        if self.kind() == kind {
            Ok(self)
        } else {
            Err(CompatibilityError::TypeMismatch)
        }
    }
}

//! An old amount, read from its own text.

use crate::errors::{ArithmeticError, CommonError};
use crate::numeric::approximation::read_finite;
use crate::numeric::decimal::{parse_decimal, Decimal};
use crate::primitives::values::Presence;
use crate::validation::WorkBudget;
use crate::Money;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LegacyFormat {
    /// Plain digits, as somebody typed them or as a decimal wrote them.
    PlainText,
    /// Printed from a floating-point number, so there may be an exponent. What was first typed is not known any more.
    PrintedFloat,
}

/// The amount, and the text it came from letter for letter. Old hashes were taken over that text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LegacyDecimal {
    value: Decimal,
    text: String,
    format: LegacyFormat,
}

impl LegacyDecimal {
    pub fn value(&self) -> &Decimal {
        &self.value
    }

    pub fn amount(&self) -> Money {
        self.value.clone().into_money()
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn format(&self) -> LegacyFormat {
        self.format
    }
}

/// Read the text under the format it is known to have. Absent, null, badly written and "not a number" are four errors, and none is zero.
pub fn parse_legacy_decimal_text(
    text: Presence<&str>,
    format: LegacyFormat,
    budget: &mut WorkBudget,
) -> Result<LegacyDecimal, CommonError> {
    let text = text.required()?;
    let value = match format {
        LegacyFormat::PlainText => parse_decimal(text, budget)?,
        LegacyFormat::PrintedFloat => {
            let value = read_finite(text, budget)?;
            // every number a float can hold is well inside this; more would write out a needless flood of zeros
            if value.scale().get().unsigned_abs() > 1100 {
                return Err(ArithmeticError::Overflow.into());
            }
            value
        }
    };
    Ok(LegacyDecimal {
        value,
        text: text.to_string(),
        format,
    })
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::errors::{RepresentationError, ValidationError};
    use crate::validation::WorkCost;
    use LegacyFormat::{PlainText, PrintedFloat};

    pub fn budget() -> WorkBudget {
        WorkBudget::new(WorkCost {
            work: 100_000,
            bytes: 100_000,
        })
    }

    fn read(text: &str, format: LegacyFormat) -> Result<LegacyDecimal, CommonError> {
        parse_legacy_decimal_text(Presence::Present(text), format, &mut budget())
    }

    #[test]
    fn the_amount_is_exact_and_the_old_text_is_kept() {
        for (text, format, amount) in [
            ("1.00", PlainText, "1"),
            ("9007199254740993", PlainText, "9007199254740993"),
            ("0.1", PrintedFloat, "0.1"),
            ("1e-7", PrintedFloat, "0.0000001"),
            (
                "1.7976931348623157e308",
                PrintedFloat,
                &format!("17976931348623157{}", "0".repeat(292)),
            ),
        ] {
            let read = read(text, format).expect("an amount");
            assert_eq!(read.amount(), Money::parse(amount).expect("an amount"));
            assert_eq!((read.text(), read.format()), (text, format));
        }
    }

    #[test]
    fn nothing_unreadable_becomes_zero() {
        let malformed = Err(RepresentationError::Malformed.into());
        assert_eq!(read("", PlainText), malformed);
        assert_eq!(read("12,5", PrintedFloat), malformed);
        assert_eq!(
            read("NaN", PrintedFloat),
            Err(ArithmeticError::Undefined.into())
        );
        assert_eq!(
            read("1e999999999", PrintedFloat),
            Err(ArithmeticError::Overflow.into())
        );
        assert!(read("1e-7", PlainText).is_err());
        let without = |text| parse_legacy_decimal_text(text, PlainText, &mut budget());
        assert_eq!(
            without(Presence::Absent),
            Err(ValidationError::Missing.into())
        );
        assert_eq!(without(Presence::Null), Err(ValidationError::Null.into()));
    }
}

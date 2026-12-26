//! Comparing values of one kind.

use std::cmp::Ordering;

use super::TypedValue;
use crate::errors::{CommonError, CompatibilityError};
use crate::numeric::decimal::{compare_decimal, Decimal};
use crate::validation::WorkBudget;

/// Whether two values are the same. Asking it of two kinds, or of two currencies, is an error and not a "no": a rule written as
/// "is not equal" would otherwise pass by mistake.
pub fn same_value(
    a: &TypedValue,
    b: &TypedValue,
    budget: &mut WorkBudget,
) -> Result<bool, CommonError> {
    match (a, b) {
        (TypedValue::Boolean(a), TypedValue::Boolean(b)) => Ok(a == b),
        (TypedValue::Identifier(a), TypedValue::Identifier(b)) => {
            if a.namespace() == b.namespace() {
                Ok(a == b)
            } else {
                Err(CompatibilityError::TypeMismatch.into())
            }
        }
        _ => Ok(compare_values(a, b, budget)?.is_eq()),
    }
}

/// Numbers and amounts by value, text letter by letter by its Unicode code, which is not the order of a dictionary. True and
/// false have no order, and neither have identifiers.
pub fn compare_values(
    a: &TypedValue,
    b: &TypedValue,
    budget: &mut WorkBudget,
) -> Result<Ordering, CommonError> {
    match (a, b) {
        (TypedValue::Number(a), TypedValue::Number(b)) => compare_decimal(a, b, budget),
        (TypedValue::Amount(a), TypedValue::Amount(b)) => {
            if a.currency() != b.currency() {
                return Err(CompatibilityError::CurrencyMismatch.into());
            }
            let (a, b) = (
                Decimal::from_money(a.amount())?,
                Decimal::from_money(b.amount())?,
            );
            compare_decimal(&a, &b, budget)
        }
        (TypedValue::Text(a), TypedValue::Text(b)) => Ok(a.cmp(b)),
        (TypedValue::Date(a), TypedValue::Date(b)) => Ok(a.cmp(b)),
        (TypedValue::Moment(a), TypedValue::Moment(b)) => Ok(a.cmp(b)),
        _ if a.kind() == b.kind() => Err(CompatibilityError::UnsupportedCapability.into()),
        _ => Err(CompatibilityError::TypeMismatch.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::Name;
    use crate::monetary::representation::{CurrencyAmount, CurrencyId};
    use crate::numeric::decimal::parse_decimal;
    use crate::primitives::identifiers::{Identifier, Namespace};
    use crate::primitives::values::ValueKind;
    use crate::temporal::{CivilDate, Instant};
    use crate::validation::WorkCost;
    use crate::Money;

    fn budget() -> WorkBudget {
        WorkBudget::new(WorkCost {
            work: 10_000,
            bytes: 10_000,
        })
    }

    fn number(text: &str) -> TypedValue {
        TypedValue::Number(parse_decimal(text, &mut budget()).expect("a number"))
    }

    fn amount(text: &str, currency: &str) -> TypedValue {
        TypedValue::Amount(CurrencyAmount::new(
            Money::parse(text).expect("an amount"),
            CurrencyId::new(currency).expect("a currency"),
        ))
    }

    fn id(kind: &str, key: &str) -> TypedValue {
        let namespace = Namespace::everywhere(Name::new(kind).expect("a name"));
        TypedValue::Identifier(Identifier::new(namespace, key).expect("an id"))
    }

    #[test]
    fn two_kinds_of_five_cannot_be_compared() {
        let fives = [
            TypedValue::Text("5".into()),
            number("5"),
            amount("5", "USD"),
            id("user", "5"),
            TypedValue::Date(CivilDate::from_day_number(5).expect("a date")),
            TypedValue::Moment(Instant::from_unix_seconds(5).expect("a moment")),
        ];
        for a in &fives {
            for b in fives.iter().filter(|b| b.kind() != a.kind()) {
                let refused = CompatibilityError::TypeMismatch;
                assert_eq!(same_value(a, b, &mut budget()), Err(refused.into()));
                assert!(a.expect_kind(b.kind()).is_err());
            }
        }
        assert!(number("5").expect_kind(ValueKind::Number).is_ok());
    }

    #[test]
    fn numbers_and_amounts_are_compared_by_value() {
        assert_eq!(
            same_value(&number("5"), &number("5.00"), &mut budget()),
            Ok(true)
        );
        assert_eq!(
            compare_values(&amount("9", "USD"), &amount("10", "USD"), &mut budget()),
            Ok(Ordering::Less)
        );
        assert_eq!(
            same_value(&amount("5", "USD"), &amount("5", "ZAR"), &mut budget()),
            Err(CompatibilityError::CurrencyMismatch.into())
        );
    }

    #[test]
    fn true_and_identifiers_are_equal_or_not_but_have_no_order() {
        let (yes, no) = (TypedValue::Boolean(true), TypedValue::Boolean(false));
        assert_eq!(same_value(&yes, &no, &mut budget()), Ok(false));
        assert!(compare_values(&yes, &no, &mut budget()).is_err());
        let (a, b) = (id("user", "a"), id("user", "b"));
        assert_eq!(same_value(&a, &b, &mut budget()), Ok(false));
        assert!(compare_values(&a, &b, &mut budget()).is_err());
        assert!(same_value(&a, &id("book", "a"), &mut budget()).is_err());
    }
}

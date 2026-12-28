//! Reading JSON, and one field of a certain kind out of it.

use std::cell::Cell;
use std::collections::HashSet;
use std::fmt;

use serde::de::{DeserializeSeed, Deserializer, Error, MapAccess, SeqAccess, Visitor};
use serde_json::Value;

use super::field;
use crate::errors::{
    CommonError, ConversionError, FieldRef, Located, RepresentationError, ValidationError,
};
use crate::numeric::decimal::{parse_decimal, Decimal};
use crate::primitives::values::Presence;
use crate::temporal::{read_date, read_moment, CivilDate, Instant};
use crate::validation::{WorkBudget, WorkCost};

/// Read JSON from outside. An object that has a field twice is refused: usually the last one would win, and a person checking the
/// text could have looked at the first.
pub fn read_json(bytes: &[u8], budget: &mut WorkBudget) -> Result<Value, CommonError> {
    let size = bytes.len() as u64;
    // it is read twice, and small values take many times their written size in memory
    budget.charge(WorkCost {
        work: size.saturating_mul(2),
        bytes: size.saturating_mul(32),
    })?;
    let repeated = Cell::new(false);
    let mut reader = serde_json::Deserializer::from_slice(bytes);
    let walked = OnceEach(&repeated).deserialize(&mut reader);
    if repeated.get() {
        return Err(ValidationError::Conflict.into());
    }
    walked.map_err(|_| RepresentationError::Malformed)?;
    serde_json::from_slice(bytes).map_err(|_| RepresentationError::Malformed.into())
}

/// Walks through JSON, keeping nothing but the names of the fields it is inside.
#[derive(Clone, Copy)]
struct OnceEach<'a>(&'a Cell<bool>);

impl<'de> DeserializeSeed<'de> for OnceEach<'_> {
    type Value = ();

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<(), D::Error> {
        deserializer.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for OnceEach<'_> {
    type Value = ();

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JSON")
    }

    fn visit_bool<E>(self, _: bool) -> Result<(), E> {
        Ok(())
    }

    fn visit_i64<E>(self, _: i64) -> Result<(), E> {
        Ok(())
    }

    fn visit_u64<E>(self, _: u64) -> Result<(), E> {
        Ok(())
    }

    fn visit_f64<E>(self, _: f64) -> Result<(), E> {
        Ok(())
    }

    fn visit_str<E>(self, _: &str) -> Result<(), E> {
        Ok(())
    }

    fn visit_unit<E>(self) -> Result<(), E> {
        Ok(())
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> Result<(), A::Error> {
        while items.next_element_seed(self)?.is_some() {}
        Ok(())
    }

    fn visit_map<A: MapAccess<'de>>(self, mut fields: A) -> Result<(), A::Error> {
        let mut seen = HashSet::new();
        while let Some(name) = fields.next_key::<String>()? {
            if !seen.insert(name) {
                self.0.set(true);
                return Err(A::Error::custom("a field is given twice"));
            }
            fields.next_value_seed(self)?;
        }
        Ok(())
    }
}

/// Text as it is, also when empty. A number is not turned into text.
pub fn text_field<'a>(object: &'a Value, name: &FieldRef) -> Result<Presence<&'a str>, Located> {
    read(object, name, text)
}

pub fn flag_field(object: &Value, name: &FieldRef) -> Result<Presence<bool>, Located> {
    read(object, name, |value| {
        value.as_bool().ok_or(ValidationError::Malformed.into())
    })
}

/// A JSON whole number. `12.5` and `12.0` are refused, and so is a number that `i64` cannot hold.
pub fn whole_number_field(object: &Value, name: &FieldRef) -> Result<Presence<i64>, Located> {
    read(object, name, |value| match value {
        Value::Number(number) => match number.as_i64() {
            Some(whole) => Ok(whole),
            None if number.is_u64() => Err(ConversionError::Unrepresentable.into()),
            None => Err(ConversionError::Inexact.into()),
        },
        _ => Err(ValidationError::Malformed.into()),
    })
}

/// An exact number: decimal text, or a whole JSON number. A JSON number with a point is refused, because by the time it gets here some
/// of its digits may already be gone.
pub fn number_field(
    object: &Value,
    name: &FieldRef,
    budget: &mut WorkBudget,
) -> Result<Presence<Decimal>, Located> {
    read(object, name, |value| match value {
        Value::Number(number) => match (number.as_i64(), number.as_u64()) {
            (Some(whole), _) => Ok(Decimal::from_integer(whole)),
            (None, Some(whole)) => Ok(Decimal::from_integer(whole)),
            (None, None) => Err(ConversionError::Inexact.into()),
        },
        _ => parse_decimal(text(value)?, budget),
    })
}

pub fn date_field(object: &Value, name: &FieldRef) -> Result<Presence<CivilDate>, Located> {
    read(object, name, |value| read_date(text(value)?))
}

/// A moment, which needs an offset or `Z`.
pub fn moment_field(object: &Value, name: &FieldRef) -> Result<Presence<Instant>, Located> {
    read(object, name, |value| read_moment(text(value)?)?.instant())
}

fn text(value: &Value) -> Result<&str, CommonError> {
    value.as_str().ok_or(ValidationError::Malformed.into())
}

fn read<'a, T>(
    object: &'a Value,
    name: &FieldRef,
    convert: impl FnOnce(&'a Value) -> Result<T, CommonError>,
) -> Result<Presence<T>, Located> {
    Ok(match field(object, name)? {
        Presence::Absent => Presence::Absent,
        Presence::Null => Presence::Null,
        Presence::Present(value) => {
            Presence::Present(convert(value).map_err(|error| error.at(name.clone()))?)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::ResourceError;
    use serde_json::json;

    fn budget() -> WorkBudget {
        WorkBudget::new(WorkCost {
            work: 100_000,
            bytes: 100_000,
        })
    }

    fn name(text: &str) -> FieldRef {
        FieldRef::new(text).expect("a name")
    }

    #[test]
    fn a_field_given_twice_is_refused_however_deep_it_is() {
        for twice in [
            r#"{"amount":"1","amount":"900"}"#,
            r#"{"lines":[{"a":1},{"b":{"c":1,"\u0063":2}}]}"#,
        ] {
            assert_eq!(
                read_json(twice.as_bytes(), &mut budget()),
                Err(ValidationError::Conflict.into())
            );
        }
        let once = r#"{"a":{"a":[1.5,-2,true,null,"x"]},"b":{"a":18446744073709551615}}"#;
        let read = read_json(once.as_bytes(), &mut budget()).expect("json");
        assert_eq!(read.to_string(), once);
    }

    #[test]
    fn broken_deep_and_oversized_json_is_refused() {
        let deep = "[".repeat(5000) + &"]".repeat(5000);
        for wrong in ["", "{", "{} {}", "{'a':1}", "NaN", &deep[..]] {
            let mut budget = WorkBudget::new(WorkCost {
                work: 1_000_000,
                bytes: 1_000_000,
            });
            assert_eq!(
                read_json(wrong.as_bytes(), &mut budget),
                Err(RepresentationError::Malformed.into())
            );
        }
        let long = " ".repeat(50_001);
        assert_eq!(
            read_json(long.as_bytes(), &mut budget()),
            Err(ResourceError::WorkExceeded.into())
        );
    }

    #[test]
    fn a_number_keeps_every_digit_or_is_refused() {
        let object = json!({
            "text": "9007199254740993.0100001",
            "whole": 9_007_199_254_740_993_u64,
            "point": 0.1,
            "word": "ten",
            "empty": "",
            "flag": true,
        });
        let number = |field: &str| number_field(&object, &name(field), &mut budget());
        for (field, digits) in [
            ("text", "9007199254740993.0100001"),
            ("whole", "9007199254740993"),
        ] {
            let Ok(Presence::Present(value)) = number(field) else {
                panic!("{field} was not read");
            };
            assert_eq!(value.into_money().to_string(), digits);
        }
        assert_eq!(
            number("point"),
            Err(CommonError::from(ConversionError::Inexact).at(name("point")))
        );
        for field in ["word", "empty", "flag"] {
            assert!(number(field).is_err(), "{field}");
        }
        assert_eq!(number("nothing"), Ok(Presence::Absent));
    }

    #[test]
    fn a_value_of_another_kind_is_an_error_at_its_field() {
        let object =
            json!({"a": "5", "b": 5, "c": 12.5, "d": "2026-02-31", "e": "2026-01-31T08:00:00"});
        let failed = |error: Option<Located>| {
            error
                .and_then(|at| at.field)
                .map(|f| f.as_str().to_string())
        };
        assert_eq!(
            failed(whole_number_field(&object, &name("a")).err()).as_deref(),
            Some("a")
        );
        assert!(text_field(&object, &name("b")).is_err());
        assert_eq!(
            whole_number_field(&object, &name("b")),
            Ok(Presence::Present(5))
        );
        assert!(whole_number_field(&object, &name("c")).is_err());
        assert!(flag_field(&object, &name("b")).is_err());
        assert!(date_field(&object, &name("d")).is_err());
        assert!(moment_field(&object, &name("e")).is_err());
    }
}

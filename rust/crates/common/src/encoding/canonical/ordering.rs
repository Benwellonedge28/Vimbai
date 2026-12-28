//! Named fields in one order.

use super::frame;
use crate::errors::{CommonError, ValidationError};
use crate::foundation::SemanticEdition;
use crate::primitives::values::Presence;
use crate::validation::{WorkBudget, WorkCost};

/// Sort by the bytes of the key. A key that comes twice is an error: neither value is chosen.
pub fn in_key_order<T>(mut entries: Vec<(&str, T)>) -> Result<Vec<(&str, T)>, ValidationError> {
    entries.sort_by_key(|(key, _)| *key);
    if entries.windows(2).any(|pair| pair[0].0 == pair[1].0) {
        return Err(ValidationError::Conflict);
    }
    Ok(entries)
}

/// The bytes of a record, the same however its fields were ordered. Used for making digests.
///
/// The meaning and its edition come first, so that two kinds of record never give the same bytes. A field that is absent, null or
/// empty is written in three ways.
pub fn write_record(
    meaning: &SemanticEdition,
    fields: Vec<(&str, Presence<&[u8]>)>,
    budget: &mut WorkBudget,
) -> Result<Vec<u8>, CommonError> {
    for (key, value) in &fields {
        let value = match value {
            Presence::Present(value) => value.len(),
            Presence::Absent | Presence::Null => 0,
        };
        // sixty-four covers the lengths, the marks and the entry itself
        let bytes = (key.len() + value + 64) as u64;
        budget.charge_passing(WorkCost { work: bytes, bytes })?;
    }
    let fields = in_key_order(fields)?;
    let mut out = Vec::new();
    frame(&mut out, meaning.name().as_str().as_bytes());
    frame(&mut out, meaning.edition().to_string().as_bytes());
    for (key, value) in fields {
        frame(&mut out, key.as_bytes());
        match value {
            Presence::Absent => out.push(b'-'),
            Presence::Null => out.push(b'0'),
            Presence::Present(value) => {
                out.push(b'=');
                frame(&mut out, value);
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::ResourceError;
    use crate::foundation::Name;

    fn record(name: &str, fields: &[(&str, Presence<&[u8]>)]) -> Result<Vec<u8>, CommonError> {
        let meaning = SemanticEdition::new(Name::new(name)?, 1)?;
        let mut budget = WorkBudget::new(WorkCost {
            work: 1000,
            bytes: 1000,
        });
        write_record(&meaning, fields.to_vec(), &mut budget)
    }

    #[test]
    fn the_order_the_fields_came_in_does_not_matter() {
        let (a, b) = (
            ("amount", Presence::Present(&b"5"[..])),
            ("book", Presence::Present(&b"x"[..])),
        );
        let bytes = record("test.entry", &[a, b]).expect("bytes");
        assert_eq!(bytes, b"10:test.entry1:16:amount=1:54:book=1:x");
        assert_eq!(record("test.entry", &[b, a]), Ok(bytes.clone()));
        assert_ne!(record("test.other", &[a, b]), Ok(bytes));
    }

    #[test]
    fn a_field_given_twice_is_refused_even_with_the_same_value() {
        let field = ("amount", Presence::Present(&b"5"[..]));
        assert_eq!(
            record("test.entry", &[field, field]),
            Err(ValidationError::Conflict.into())
        );
    }

    #[test]
    fn absent_null_empty_and_not_there_at_all_give_different_bytes() {
        let with = |value| record("test.entry", &[("note", value)]).expect("bytes");
        let all = [
            with(Presence::Absent),
            with(Presence::Null),
            with(Presence::Present(b"")),
            with(Presence::Present(b"0")),
            record("test.entry", &[]).expect("bytes"),
        ];
        for a in 0..all.len() {
            for b in 0..a {
                assert_ne!(all[a], all[b]);
            }
        }
    }

    #[test]
    fn a_record_too_large_for_the_budget_is_refused() {
        let large = vec![0; 2000];
        assert!(matches!(
            record("test.entry", &[("file", Presence::Present(&large))]),
            Err(CommonError::Resource(
                ResourceError::WorkExceeded | ResourceError::MemoryExceeded
            ))
        ));
    }
}

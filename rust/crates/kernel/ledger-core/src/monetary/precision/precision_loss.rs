//! Writing an amount in fewer places than it has would lose a digit. That is refused; it is never done by cutting or rounding quietly.

use vimbai_common::Money;

use crate::foundation::errors::LedgerError;

/// The amount in `places`, or a refusal if that would change it.
pub fn in_places(amount: &Money, places: i64) -> Result<String, LedgerError> {
    let written = amount.to_fixed(places);
    if Money::parse(&written).ok().as_ref() != Some(amount) {
        return Err(LedgerError::TooManyPlaces { line: 0 });
    }
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fewer_places_than_the_amount_has_is_refused() {
        assert_eq!(
            in_places(&Money::parse("10.5").unwrap(), 2).unwrap(),
            "10.50"
        );
        assert!(in_places(&Money::parse("10.125").unwrap(), 2).is_err());
    }
}

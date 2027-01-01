//! Quantities are conserved per item and unit: what goes out of one place comes into another in the same item and unit. Units are never
//! converted to make it so.

use std::collections::BTreeMap;

use vimbai_common::Money;

use crate::foundation::errors::LedgerError;

/// Movements as (item, unit, signed quantity).
pub fn check_quantities(movements: &[(&str, &str, Money)]) -> Result<(), LedgerError> {
    let mut held: BTreeMap<(&str, &str), Money> = BTreeMap::new();
    for (item, unit, moved) in movements {
        let left = held.entry((item, unit)).or_insert_with(Money::zero);
        *left = left.plus(moved);
    }
    match held.into_iter().find(|(_, left)| !left.is_zero()) {
        Some(((item, unit), _)) => Err(LedgerError::Unbalanced {
            currency: format!("{item} in {unit}"),
        }),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kilogram_out_is_not_matched_by_a_gram_in() {
        let m = |text: &str| Money::parse(text).unwrap();
        assert!(check_quantities(&[("rice", "kg", m("-1")), ("rice", "kg", m("1"))]).is_ok());
        assert!(check_quantities(&[("rice", "kg", m("-1")), ("rice", "g", m("1000"))]).is_err());
        assert!(check_quantities(&[("rice", "kg", m("-1")), ("beans", "kg", m("1"))]).is_err());
    }
}

//! How a money is written: the places the ledger keeps (six, for every money) and the places it is usually shown in (two for dollars,
//! none for yen). Showing fewer places never changes what is kept.

use vimbai_common::Money;

use crate::currency::reference::CurrencyRef;
use crate::monetary::precision::scale_constraints::JOURNAL_PLACES;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Denomination {
    pub currency: CurrencyRef,
    pub display_places: u32,
}

impl Denomination {
    pub const STORED_PLACES: i64 = JOURNAL_PLACES;

    /// The amount as kept, with every place.
    pub fn stored(&self, amount: &Money) -> String {
        amount.to_fixed(Self::STORED_PLACES)
    }

    /// True when showing it in its usual places would hide a digit; the caller then shows every place.
    pub fn display_hides_a_digit(&self, amount: &Money) -> bool {
        Money::parse(&amount.to_fixed(i64::from(self.display_places)))
            .ok()
            .as_ref()
            != Some(amount)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_kept_has_six_places_and_a_short_display_never_hides_a_digit_unnoticed() {
        let dollars = Denomination {
            currency: CurrencyRef::new("USD", 1).unwrap(),
            display_places: 2,
        };
        let amount = Money::parse("10.125").unwrap();
        assert_eq!(dollars.stored(&amount), "10.125000");
        assert!(dollars.display_hides_a_digit(&amount));
        assert!(!dollars.display_hides_a_digit(&Money::parse("10.12").unwrap()));
    }
}

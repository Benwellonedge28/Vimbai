//! The smallest part a currency is divided into.

use std::num::NonZeroU32;

use vimbai_common::Money;

/// How a currency is divided. Not knowing is an answer of its own: it is never read as none or as two.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MinorUnits {
    /// So many decimal places: none for a yen, two for a dollar, three for a dinar.
    Decimal(u8),
    /// So many parts to one, where that is not a power of ten: 240 old pence to a pound. It is not divided in decimal
    /// places, so [`places`](Self::places) has no answer.
    Parts(NonZeroU32),
    /// The source says it has none to speak of, as for gold.
    NotApplicable,
    Unknown,
}

impl MinorUnits {
    /// The decimal places, when the currency has them.
    pub fn places(self) -> Option<i64> {
        match self {
            Self::Decimal(places) => Some(places.into()),
            Self::Parts(_) | Self::NotApplicable | Self::Unknown => None,
        }
    }

    /// Whether this amount can be paid: it has no part smaller than the smallest unit. `None` when that is not known.
    pub fn can_be_paid(self, amount: &Money) -> Option<bool> {
        let parts = match self {
            Self::Decimal(places) => return Some(amount.round(places.into()) == *amount),
            Self::Parts(parts) => amount.times(&Money::from_u64(parts.get().into())),
            Self::NotApplicable | Self::Unknown => return None,
        };
        Some(parts.round(0) == parts)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_smaller_than_the_smallest_unit_cannot_be_paid() {
        let money = |text: &str| Money::parse(text).expect("an amount");
        let yen = MinorUnits::Decimal(0);
        assert_eq!(yen.can_be_paid(&money("100")), Some(true));
        assert_eq!(yen.can_be_paid(&money("100.000000")), Some(true));
        assert_eq!(yen.can_be_paid(&money("100.50")), Some(false));
        let dinar = MinorUnits::Decimal(3);
        assert_eq!(dinar.can_be_paid(&money("-1.234")), Some(true));
        assert_eq!(dinar.can_be_paid(&money("1.2345")), Some(false));
        // every digit counts, however long the amount is
        let long = "98765432109876543210987654321.001";
        assert_eq!(dinar.can_be_paid(&money(long)), Some(true));
        assert_eq!(dinar.can_be_paid(&money(&format!("{long}1"))), Some(false));
    }

    #[test]
    fn a_pound_of_240_pence_is_not_a_pound_of_100() {
        let money = |text: &str| Money::parse(text).expect("an amount");
        let old_pound = MinorUnits::Parts(NonZeroU32::new(240).expect("a count"));
        // one shilling is twelve pence, sixpence is six
        assert_eq!(old_pound.can_be_paid(&money("0.05")), Some(true));
        assert_eq!(old_pound.can_be_paid(&money("0.025")), Some(true));
        assert_eq!(old_pound.can_be_paid(&money("0.01")), Some(false));
        assert_eq!(old_pound.places(), None);
    }

    #[test]
    fn not_knowing_is_not_two_places() {
        for unknown in [MinorUnits::Unknown, MinorUnits::NotApplicable] {
            assert_eq!(unknown.places(), None);
            assert_eq!(unknown.can_be_paid(&Money::from_i64(1)), None);
        }
    }
}

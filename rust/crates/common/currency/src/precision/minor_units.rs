//! The smallest part a currency is divided into.

use vimbai_common::Money;

/// How a currency is divided. Not knowing is an answer of its own: it is never read as none or as two.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MinorUnits {
    /// So many decimal places: none for a yen, two for a dollar, three for a dinar.
    Decimal(u8),
    /// The source says it has none to speak of, as for gold.
    NotApplicable,
    Unknown,
}

impl MinorUnits {
    /// The decimal places, when the currency has them.
    pub fn places(self) -> Option<i64> {
        match self {
            Self::Decimal(places) => Some(places.into()),
            Self::NotApplicable | Self::Unknown => None,
        }
    }

    /// Whether this amount can be paid: it has no part smaller than the smallest unit. `None` when that is not known.
    pub fn can_be_paid(self, amount: &Money) -> Option<bool> {
        self.places().map(|places| amount.round(places) == *amount)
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
    fn not_knowing_is_not_two_places() {
        for unknown in [MinorUnits::Unknown, MinorUnits::NotApplicable] {
            assert_eq!(unknown.places(), None);
            assert_eq!(unknown.can_be_paid(&Money::from_i64(1)), None);
        }
    }
}

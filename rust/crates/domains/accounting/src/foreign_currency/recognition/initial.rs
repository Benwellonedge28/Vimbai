//! Initial recognition: the item is converted at the approved measurement date, keeping the original value, the
//! functional value and which quote was used.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exposure {
    pub original: Money,
    pub original_currency: String,
    pub functional: Money,
    pub quote: String,
}

pub fn recognise(original: &Money, currency: &str, rate: &Money, quote: &str) -> Exposure {
    Exposure {
        original: original.clone(),
        original_currency: currency.into(),
        functional: original.times(rate),
        quote: quote.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eur_100_at_1_10_carries_usd_110() {
        let exposure = recognise(
            &Money::parse("100").unwrap(),
            "EUR",
            &Money::parse("1.10").unwrap(),
            "q-initial",
        );
        assert_eq!(exposure.functional, Money::parse("110").unwrap());
        assert_eq!(exposure.original, Money::parse("100").unwrap());
    }
}

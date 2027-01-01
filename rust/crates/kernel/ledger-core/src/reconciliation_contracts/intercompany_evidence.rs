//! Matching what one company says it is owed with what another says it owes. Each side's figure comes from its own Book, in its own
//! currency; where the currencies differ, the rate and its date must be given, and the two are compared only through it.

use vimbai_common::Money;

pub struct Side<'a> {
    pub book: &'a str,
    pub currency: &'a str,
    pub amount: Money,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Intercompany {
    Matches,
    Differs(Money),
    NeedsARate,
}

/// `rate` converts the owing side into the owed side's currency, when the two differ.
pub fn compare(owed: &Side<'_>, owing: &Side<'_>, rate: Option<&Money>) -> Intercompany {
    let owing_in_owed = if owed.currency == owing.currency {
        owing.amount.clone()
    } else if let Some(rate) = rate {
        owing.amount.times(rate)
    } else {
        return Intercompany::NeedsARate;
    };
    let gap = owed.amount.minus(&owing_in_owed);
    if gap.is_zero() {
        Intercompany::Matches
    } else {
        Intercompany::Differs(gap)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_currencies_are_compared_only_through_a_given_rate() {
        let m = |text: &str| Money::parse(text).unwrap();
        let owed = Side {
            book: "parent",
            currency: "USD",
            amount: m("110"),
        };
        let owing = Side {
            book: "subsidiary",
            currency: "EUR",
            amount: m("100"),
        };
        assert_eq!(compare(&owed, &owing, None), Intercompany::NeedsARate);
        assert_eq!(
            compare(&owed, &owing, Some(&m("1.1"))),
            Intercompany::Matches
        );
        assert_eq!(
            compare(&owed, &owing, Some(&m("1.05"))),
            Intercompany::Differs(m("5"))
        );
        assert_eq!((owed.book, owing.book), ("parent", "subsidiary"));
    }
}

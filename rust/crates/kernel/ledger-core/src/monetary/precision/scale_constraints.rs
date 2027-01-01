//! The journal holds six decimal places. An amount with a nonzero digit past them is refused, never rounded (decided by the owner on
//! 2027-01-01). Inside the kernel `Money` has no fixed scale; the limit is the journal's.

use vimbai_common::Money;

pub const JOURNAL_PLACES: i64 = 6;

/// True when the amount says nothing past the sixth decimal place. `1.5000000` is within; `1.5000001` is not.
pub fn within_journal_scale(amount: &Money) -> bool {
    amount.round(JOURNAL_PLACES) == *amount
}

/// The amount written with exactly six places, the same text for `1.5` and `1.500000`.
pub fn journal_text(amount: &Money) -> String {
    amount.to_fixed(JOURNAL_PLACES)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_seventh_place_is_refused_and_trailing_zeros_are_not() {
        let read = |text| Money::parse(text).expect("an amount");
        assert!(within_journal_scale(&read("1.5000000")));
        assert!(!within_journal_scale(&read("1.5000001")));
        assert_eq!(journal_text(&read("1.5")), journal_text(&read("1.500000")));
    }
}

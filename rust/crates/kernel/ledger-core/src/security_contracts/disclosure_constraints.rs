//! What a reader may be shown of an entry, by what they may see: everything, its totals only, or nothing of its amounts. Whatever is held
//! back is marked withheld, never shown as zero or empty.

use crate::diagnostics::redaction::Field;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sight {
    Full,
    TotalsOnly,
    NoAmounts,
}

pub fn line_amount(sight: Sight, amount: &str) -> Field {
    match sight {
        Sight::Full => Field::Shown(amount.to_owned()),
        Sight::TotalsOnly | Sight::NoAmounts => Field::Withheld,
    }
}

pub fn total(sight: Sight, amount: &str) -> Field {
    match sight {
        Sight::Full | Sight::TotalsOnly => Field::Shown(amount.to_owned()),
        Sight::NoAmounts => Field::Withheld,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reader_with_totals_only_sees_the_total_and_the_lines_are_withheld_not_zero() {
        assert_eq!(line_amount(Sight::TotalsOnly, "5.00"), Field::Withheld);
        assert_eq!(
            total(Sight::TotalsOnly, "5.00"),
            Field::Shown("5.00".into())
        );
        assert_eq!(total(Sight::NoAmounts, "5.00"), Field::Withheld);
        assert_ne!(
            line_amount(Sight::NoAmounts, "5.00"),
            Field::Shown("0".into())
        );
    }
}

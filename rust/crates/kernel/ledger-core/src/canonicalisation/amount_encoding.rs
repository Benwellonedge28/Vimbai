//! How an amount is written into canonical bytes: as an amount field holding its six-place text, every place shown. An amount with a
//! digit past six places is refused before anything is written.

use vimbai_common::Money;

use crate::canonicalisation::encoding::Encoder;
use crate::foundation::errors::LedgerError;
use crate::monetary::precision::scale_constraints::{journal_text, within_journal_scale};

pub fn put_amount(out: &mut Encoder<'_>, number: u16, amount: &Money) -> Result<(), LedgerError> {
    if !within_journal_scale(amount) {
        return Err(LedgerError::TooManyPlaces { line: 0 });
    }
    out.amount(number, &journal_text(amount))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::budget;

    #[test]
    fn twenty_five_and_twenty_five_point_oh_write_the_same_bytes_and_a_seventh_place_writes_none() {
        let bytes = |text: &str| {
            let mut work = budget();
            let mut out = Encoder::new(&mut work);
            put_amount(&mut out, 1, &Money::parse(text).unwrap()).map(|_| out.finish())
        };
        assert_eq!(bytes("25").unwrap(), bytes("25.0").unwrap());
        assert!(bytes("25").unwrap().ends_with(b"25.000000"));
        assert!(bytes("0.0000001").is_err());
    }
}

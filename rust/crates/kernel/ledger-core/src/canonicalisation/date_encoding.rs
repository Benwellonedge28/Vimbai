//! How a day is written: a date field holding YYYY-MM-DD from a checked civil date, so no other spelling of the same day is possible.

use vimbai_common::temporal::CivilDate;

use crate::canonicalisation::encoding::Encoder;
use crate::foundation::errors::LedgerError;

pub fn put_date(out: &mut Encoder<'_>, number: u16, day: CivilDate) -> Result<(), LedgerError> {
    out.date(
        number,
        &format!("{:04}-{:02}-{:02}", day.year(), day.month(), day.day()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::budget;

    #[test]
    fn a_day_is_written_with_four_two_and_two_digits() {
        let mut work = budget();
        let mut out = Encoder::new(&mut work);
        put_date(&mut out, 3, CivilDate::new(2027, 2, 3).unwrap()).unwrap();
        assert!(out.finish().ends_with(b"2027-02-03"));
        assert_eq!(
            CivilDate::new(2027, 2, 3).unwrap().to_string(),
            "2027-02-03"
        );
    }
}

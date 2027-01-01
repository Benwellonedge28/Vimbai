//! The day an entry takes effect: a civil date, read strictly as YYYY-MM-DD, with no time and no zone. The time an entry was recorded is
//! a different fact and decides nothing financial.

use vimbai_common::temporal::{read_date, CivilDate};

use crate::foundation::errors::LedgerError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EffectiveDate(pub CivilDate);

impl EffectiveDate {
    pub fn read(text: &str) -> Result<Self, LedgerError> {
        let strict = text.len() == 10 && text.as_bytes()[4] == b'-' && text.as_bytes()[7] == b'-';
        let refused = || LedgerError::Unreadable {
            what: "a day as YYYY-MM-DD",
            said: text.to_owned(),
        };
        if !strict {
            return Err(refused());
        }
        read_date(text).map(Self).map_err(|_| refused())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_is_read_only_as_year_month_day() {
        assert!(EffectiveDate::read("2027-02-28").is_ok());
        for wrong in [
            "2027-02-29",
            "2027-2-3",
            "2027-01-01T00:00:00Z",
            "01/02/2027",
            "",
        ] {
            assert!(EffectiveDate::read(wrong).is_err(), "{wrong}");
        }
        assert!(
            EffectiveDate::read("2027-01-01").unwrap() < EffectiveDate::read("2027-01-02").unwrap()
        );
    }
}

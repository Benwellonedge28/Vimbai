//! A classification, such as a tax category or a reporting line, is a code in a named scheme that is valid for a span of days. A code is
//! accepted only in its scheme and only on a day it is valid.

use vimbai_common::temporal::CivilDate;

use crate::foundation::errors::LedgerError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Classification {
    pub scheme: String,
    pub code: String,
    pub valid_from: CivilDate,
    pub valid_until: Option<CivilDate>,
}

pub fn check_classification<'a>(
    known: &'a [Classification],
    scheme: &str,
    code: &str,
    day: CivilDate,
) -> Result<&'a Classification, LedgerError> {
    known
        .iter()
        .find(|one| {
            one.scheme == scheme
                && one.code == code
                && one.valid_from <= day
                && one.valid_until.is_none_or(|end| day <= end)
        })
        .ok_or(LedgerError::Unreadable {
            what: "a classification valid on that day",
            said: code.to_owned(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_counts_only_in_its_scheme_and_on_days_it_is_valid() {
        let day = |m, d| CivilDate::new(2027, m, d).unwrap();
        let known = [Classification {
            scheme: "vat".into(),
            code: "standard".into(),
            valid_from: day(1, 1),
            valid_until: Some(day(6, 30)),
        }];
        assert!(check_classification(&known, "vat", "standard", day(3, 1)).is_ok());
        assert!(check_classification(&known, "vat", "standard", day(7, 1)).is_err());
        assert!(check_classification(&known, "gst", "standard", day(3, 1)).is_err());
    }
}

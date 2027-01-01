//! The money a Book keeps its accounts in, and from which day. A Book that changes its money keeps the earlier one for the days before
//! the change; a day before any is set has none, and is refused rather than given a default.

use vimbai_common::temporal::CivilDate;

use crate::currency::reference::CurrencyRef;
use crate::foundation::errors::LedgerError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FunctionalFrom {
    pub currency: CurrencyRef,
    pub from: CivilDate,
}

pub fn functional_on(
    history: &[FunctionalFrom],
    day: CivilDate,
) -> Result<&CurrencyRef, LedgerError> {
    history
        .iter()
        .filter(|one| one.from <= day)
        .max_by_key(|one| one.from)
        .map(|one| &one.currency)
        .ok_or(LedgerError::Unreadable {
            what: "the Book's money on that day",
            said: day.to_string(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_day_is_in_the_money_the_book_kept_then() {
        let history = [
            FunctionalFrom {
                currency: CurrencyRef::new("USD", 1).unwrap(),
                from: CivilDate::new(2026, 1, 1).unwrap(),
            },
            FunctionalFrom {
                currency: CurrencyRef::new("ZWG", 1).unwrap(),
                from: CivilDate::new(2027, 3, 1).unwrap(),
            },
        ];
        assert_eq!(
            functional_on(&history, CivilDate::new(2027, 2, 28).unwrap())
                .unwrap()
                .code(),
            "USD"
        );
        assert_eq!(
            functional_on(&history, CivilDate::new(2027, 3, 1).unwrap())
                .unwrap()
                .code(),
            "ZWG"
        );
        assert!(functional_on(&history, CivilDate::new(2025, 12, 31).unwrap()).is_err());
    }
}

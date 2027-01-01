//! An accounting period as a Book's calendar defines it: the Book, the calendar's edition, the period's name and its first and last days.
//! A period of another Book or another calendar edition is not this one, even with the same name.

use vimbai_common::temporal::CivilDate;

use crate::foundation::errors::LedgerError;
use crate::foundation::scope::LedgerScope;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PeriodRef {
    pub scope: LedgerScope,
    pub calendar_edition: u32,
    pub name: String,
    pub first: CivilDate,
    pub last: CivilDate,
}

impl PeriodRef {
    pub fn new(
        scope: LedgerScope,
        calendar_edition: u32,
        name: &str,
        first: CivilDate,
        last: CivilDate,
    ) -> Result<Self, LedgerError> {
        if last < first {
            return Err(LedgerError::Unreadable {
                what: "a period that ends on or after it starts",
                said: name.to_owned(),
            });
        }
        Ok(Self {
            scope,
            calendar_edition,
            name: name.to_owned(),
            first,
            last,
        })
    }

    pub fn holds(&self, day: CivilDate) -> bool {
        self.first <= day && day <= self.last
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::identifiers::BookId;

    #[test]
    fn a_period_holds_its_days_and_the_same_name_in_another_book_is_another_period() {
        let day = |m, d| CivilDate::new(2027, m, d).unwrap();
        let book = |id: &str| LedgerScope::book(BookId::new(id).unwrap());
        let jan = PeriodRef::new(book("b1"), 1, "2027-01", day(1, 1), day(1, 31)).unwrap();
        assert!(jan.holds(day(1, 31)) && !jan.holds(day(2, 1)));
        assert_ne!(
            jan,
            PeriodRef::new(book("b2"), 1, "2027-01", day(1, 1), day(1, 31)).unwrap()
        );
        assert!(PeriodRef::new(book("b1"), 1, "bad", day(2, 1), day(1, 1)).is_err());
    }
}

//! One financial year.

use vimbai_common::temporal::DatePeriod;

use super::FiscalPeriod;
use crate::civil::Month;
use crate::CalendarError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Length {
    Full,
    /// Cut off, because the next year started by another rule.
    Short,
    /// With the days before the next rule added to it.
    Long,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FiscalYear {
    pub(crate) name: String,
    pub(crate) number: u16,
    pub(crate) days: DatePeriod,
    pub(crate) length: Length,
    pub(crate) periods: Vec<FiscalPeriod>,
}

impl FiscalYear {
    /// `2027` for a year that ends in 2027. When two years end in 2027 the name has the month too, such as `2027-03`.
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn days(&self) -> DatePeriod {
        self.days
    }

    pub fn length(&self) -> Length {
        self.length
    }

    pub fn periods(&self) -> &[FiscalPeriod] {
        &self.periods
    }

    /// Every month that has a day in the year.
    pub fn months(&self) -> Result<Vec<Month>, CalendarError> {
        crate::civil::months_of(self.days)
    }
}

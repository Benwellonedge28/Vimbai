//! A price paid in equal parts, a number of months apart, from a first day.

use vimbai_common::temporal::CivilDate;

use crate::ContractError;

/// So many instalments, the first due on a day and each later one so many months after the first. A day past the end of a short month
/// falls on its last day: from 31 January, monthly, the next are 28 February and 31 March.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InstalmentPlan {
    pub count: u32,
    pub first_due: CivilDate,
    pub every_months: u32,
}

impl InstalmentPlan {
    pub fn new(count: u32, first_due: CivilDate, every_months: u32) -> Result<Self, ContractError> {
        if count == 0 || count > 600 {
            return Err(ContractError::Definition(
                "a price is paid in 1 to 600 instalments".to_owned(),
            ));
        }
        if every_months == 0 || every_months > 120 {
            return Err(ContractError::Definition(
                "instalments are 1 to 120 months apart".to_owned(),
            ));
        }
        Ok(Self {
            count,
            first_due,
            every_months,
        })
    }
}

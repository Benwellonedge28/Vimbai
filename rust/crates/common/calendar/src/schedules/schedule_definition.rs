//! What a contract says about its dates.

use std::num::NonZeroU16;

use vimbai_common::temporal::CivilDate;

use crate::arithmetic::MonthEnd;
use crate::business_days::WorkingDays;
use crate::conventions::business_day::Convention;

/// Which end of the contract the whole periods are counted from. The days left over are at the other end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CountedFrom {
    Start,
    End,
}

/// What becomes of days that do not make a whole period.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OddPeriod {
    /// A period of their own.
    Short,
    /// They make the period beside them longer.
    Long,
}

#[derive(Clone, Copy)]
pub struct ScheduleDefinition<'a> {
    pub first_day: CivilDate,
    /// The day it ends. It is not a day of the last period.
    pub last_day: CivilDate,
    pub months: NonZeroU16,
    pub month_end: MonthEnd,
    pub counted_from: CountedFrom,
    pub odd_period: OddPeriod,
    /// Where a day of payment goes that is not a working day. The periods themselves do not move.
    pub convention: Convention,
    /// Working days from the end of a period to its payment.
    pub pays_after: i64,
    /// Working days before a period starts on which its rate is fixed, when it is.
    pub fixes_before: Option<i64>,
    /// Needed when anything above asks for working days.
    pub calendar: Option<&'a dyn WorkingDays>,
}

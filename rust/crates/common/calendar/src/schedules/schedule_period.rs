//! One period of a contract.

use vimbai_common::temporal::CivilDate;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SchedulePeriod {
    /// From 1.
    pub number: usize,
    pub starts: CivilDate,
    /// The next period starts on this day.
    pub ends: CivilDate,
    /// False for a first or last period that is shorter or longer than the others.
    pub is_whole: bool,
    /// Two periods may be paid on one day. They stay two.
    pub pays_on: CivilDate,
    pub fixes_on: Option<CivilDate>,
}

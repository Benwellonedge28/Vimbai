//! One holiday on one day.

use vimbai_common::temporal::CivilDate;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Holiday {
    pub name: String,
    pub day: CivilDate,
    /// The holiday's own day, when it is also kept on this one.
    pub moved_from: Option<CivilDate>,
}

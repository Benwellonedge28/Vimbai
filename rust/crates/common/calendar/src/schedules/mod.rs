//! The dates of a contract: from when to when each period runs, and on which day it is paid.
//!
//! Dates only. What is paid is worked out by whoever asked.

mod schedule_definition;
mod schedule_generator;
mod schedule_period;

pub use schedule_definition::{CountedFrom, OddPeriod, ScheduleDefinition};
pub use schedule_period::SchedulePeriod;

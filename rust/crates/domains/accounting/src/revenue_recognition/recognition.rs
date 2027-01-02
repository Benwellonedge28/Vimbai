//! The timing of recognition: at a point in time or over time, as typed decisions.

pub mod completion;
pub mod over_time;
pub mod point_in_time;
pub mod progress_measurement;

#[derive(Debug, PartialEq, Eq)]
pub enum Timing {
    PointInTime,
    OverTime,
}

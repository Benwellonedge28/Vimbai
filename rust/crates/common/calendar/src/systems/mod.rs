//! Other calendars than the one of `CivilDate`.
//!
//! A day has one place in each of them. Records keep the day itself, and these calendars only say how it is called.

mod buddhist;
mod calendar_algorithm;
mod calendar_capabilities;
mod calendar_system;
mod coptic;
mod ethiopian;
mod gregorian;
mod hebrew;
mod indian;
mod islamic;
mod japanese;
mod julian;
mod persian;

pub use calendar_capabilities::Certainty;
pub use calendar_system::{CalendarSystem, NamedDate};

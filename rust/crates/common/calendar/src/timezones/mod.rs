//! What day and time it is in a place.
//!
//! The rules come from the IANA Time Zone Database. Nothing here reads a clock: the moment is always given.

mod iana;
mod local_resolution;
mod timezone;

pub use iana::{names, version};
pub use local_resolution::Local;
pub use timezone::TimeZone;

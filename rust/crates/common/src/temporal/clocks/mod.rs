//! Asking what time it is. A clock says when something was recorded, never which date an entry belongs to.

mod contract;
mod supplied;
mod system;

pub use contract::{SteadyClock, WallClock};
pub use supplied::Supplied;
pub use system::{SystemSteadyClock, SystemWallClock};

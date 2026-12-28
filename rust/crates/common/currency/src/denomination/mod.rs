//! The notes and coins of a currency. Counting them and holding them is done elsewhere.

mod catalogue;
mod circulation_status;
#[allow(clippy::module_inception)]
mod denomination;
mod issue_series;

pub(crate) use issue_series::every_denomination;

pub use circulation_status::CirculationStatus;
pub use denomination::{Denomination, DenominationKind};

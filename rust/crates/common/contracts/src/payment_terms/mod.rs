//! When each part of the price is due.

mod instalment_terms;
mod payment_schedule;

pub use instalment_terms::InstalmentPlan;
pub use payment_schedule::{schedule, Instalment};

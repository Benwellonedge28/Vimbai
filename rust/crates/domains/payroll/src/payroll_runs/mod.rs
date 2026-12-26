//! A pay run: who is paid for a month, what is taken off, and what each person takes home.
//!
//! * [`input_snapshot`] reads what the Book stated and refuses what cannot be true.
//! * [`worker_results`] works out one person's pay from it.
//! * [`totals`] adds the people up.
//! * [`registry`] keeps the run and answers for it.
//! * [`revision`] moves it: changed, approved, cancelled, posted.
//!
//! Nothing here knows a tax rate. A percentage is used only when the Book states it, so an item nobody stated is not
//! taken off anybody's pay.

pub mod input_snapshot;
pub mod registry;
pub mod revision;
pub mod totals;
pub mod worker_results;

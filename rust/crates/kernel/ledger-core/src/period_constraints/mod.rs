//! The periods a Book's days fall in. Accounting owns closing a period; the kernel checks entries against the period given.

pub mod adjustment_period;
pub mod backdating;
pub mod calendar_reference;
pub mod closed_period;
pub mod closing_preconditions;
pub mod concurrent_closure;
pub mod effective_date;
pub mod open_period;
pub mod period_reference;
pub mod period_snapshot;
pub mod reopening_evidence;
pub mod verification;

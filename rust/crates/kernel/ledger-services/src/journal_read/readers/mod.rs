//! The journal read by one thing at a time: an account, a business day, an id, a period, a recording day, a source or a transaction.
//! Each reads the same posted journal and narrows it; none reads anything else.

pub mod by_account;
pub mod by_effective_date;
pub mod by_identifier;
pub mod by_period;
pub mod by_recording_time;
pub mod by_source;
pub mod by_transaction;

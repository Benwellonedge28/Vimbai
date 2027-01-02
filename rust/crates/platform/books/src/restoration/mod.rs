//! Restoring a Book from a backup: a request that says what kind of restore it is, an inspection of what the backup
//! holds, a frozen plan, a separate authorisation for staging and for going live, and compatibility checks. A restore
//! supplies data and evidence; it never supplies authority.

pub mod authorization;
pub mod compatibility;
pub mod inspection;
pub mod plan;
pub mod request;

pub mod full;
pub mod point_in_time;
pub mod reconciliation;
pub mod selective;
pub mod validation;

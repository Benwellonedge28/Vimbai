//! Keeping and letting go of a Book's records: the policy in force, whether a record is eligible, legal holds, the
//! retention of backups and snapshots, and requests to dispose. A request is not a deletion, and a hold stops one.

pub mod backup_retention;
pub mod disposal_request;
pub mod eligibility;
pub mod evidence;
pub mod legal_hold_reference;
pub mod policy_reference;
pub mod snapshot_retention;

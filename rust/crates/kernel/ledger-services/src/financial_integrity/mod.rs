//! Checking a Book's records hold together: each check a rule with its own edition, run against one set of evidence in a planned
//! order, its outcome kept as pass, fail, indeterminate, not run or cancelled, and the grade earned only from mandatory checks that
//! ran over complete evidence. The older service's counts and pass rate stay in `crate::integrity`, apart from this.

pub mod assurance;
pub mod check_catalogue;
pub mod check_reference;
pub mod check_scope;
pub mod check_status;
pub mod checks;
pub mod completeness;
pub mod context;
pub mod engine;
pub mod evidence;
pub mod execution;
pub mod findings;
pub mod reports;
pub mod request;
pub mod result;

pub use check_catalogue::Check;
pub use check_status::Status;
pub use engine::run;
pub use evidence::Evidence;
pub use request::IntegrityRequest;
pub use result::IntegrityResult;

#[cfg(test)]
mod engine_tests;

//! Policy creation and guarded changes to an active revision.

pub(crate) mod activation;
pub mod creation;
pub mod retirement;
pub mod revision;
pub mod approval;
pub(crate) mod rollback;
pub(crate) mod suspension;

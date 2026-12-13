//! Apply the shared stale-decision check during offline lease revalidation.

pub(crate) use crate::concurrency_security::stale_decision::require_current as require_fresh_authority;

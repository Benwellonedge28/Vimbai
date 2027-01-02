//! Setting a new Book up: a request, a plan of steps, the steps run with a checkpoint after each, a result, and a way
//! back when a step fails. Each record is bound to one Book and edition, and planned, applied and verified steps are
//! kept apart, so a retry resumes only what is known to be unfinished.

pub mod checkpoints;
pub mod initialisation;
pub mod plan;
pub mod request;
pub mod result;
pub mod rollback;
pub mod validation;

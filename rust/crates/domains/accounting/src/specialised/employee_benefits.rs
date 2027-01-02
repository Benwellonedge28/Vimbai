//! Employee benefits: short-term, post-employment and termination obligations kept apart, each with its own authorised
//! measurement inputs.

pub mod post_employment;
pub mod short_term;
pub mod termination;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    ShortTerm,
    PostEmployment,
    Termination,
}

//! Suggestions for an entry described in words: which template fits, why, and what is still unknown. A suggestion is never posted.

pub mod ambiguity;
pub mod candidate;
pub mod explanation;
pub mod request;
pub mod result;

pub use result::suggest;

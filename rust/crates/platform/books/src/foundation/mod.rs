//! The Book's foundation: what a Book is, independent of how any client labels it.
//!
//! Six launch profiles share one Book engine under stable type ids, and the five tiers older Books were opened with are
//! kept as they were written. A Book whose type is missing or unknown is unresolved, never Personal by default. Importing
//! this module changes no authority and writes nothing.

pub mod book;
pub mod book_type;
pub mod capabilities;
pub mod checkpoint;
pub mod descriptor;
pub mod generation;
pub mod identity;
pub mod invariants;
pub mod ownership;
pub mod reference;
pub mod revision;
pub mod scope;
pub mod state;

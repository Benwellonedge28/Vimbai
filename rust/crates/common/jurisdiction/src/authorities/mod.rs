//! The bodies that govern, tax, judge or supervise somewhere, and which took over from which.
//!
//! An authority is a reference: what it is called, what it does, where, and the law that makes it. Whether its rules apply to a
//! business is for the part that owns those rules.

mod authority_definition;
mod authority_kind;
mod succession;

pub use authority_definition::AuthorityDefinition;
pub use authority_kind::AuthorityKind;
pub use succession::AuthoritySuccession;

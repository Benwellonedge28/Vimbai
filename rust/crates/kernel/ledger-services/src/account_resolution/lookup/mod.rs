//! The ways an account is looked up in a pinned chart, each typed: by number, by chart reference, by purpose, by role, a page at a
//! time. None of them falls back to matching a name; that is the compatibility path's alone.

pub mod by_identifier;
pub mod by_purpose;
pub mod by_reference;
pub mod by_role;
pub mod paginated;

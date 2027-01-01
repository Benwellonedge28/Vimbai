//! The reference as earlier clients read it: the account types they spelled, the answers they were given and the templates they
//! rendered, each marked as the older form so nothing reads it as a newer promise.

pub mod legacy_account_types;
pub mod legacy_responses;
pub mod legacy_templates;

/// The label every older form carries.
pub const QUALIFICATION: &str = "compatibility";

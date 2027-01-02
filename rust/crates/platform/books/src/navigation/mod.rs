//! What the app shows a person for a Book: one projection of the Book they may see, the actions that apply to it now,
//! and why any other action is not there. Navigation reads decisions made elsewhere; it never makes one.

pub mod availability;
pub mod capability_entries;
pub mod configuration;
pub mod descriptor;
pub mod entitlement_context;
pub mod validation;

//! Restoring a whole Book: staged into an isolated, read-only generation, components replayed at their recorded cuts,
//! then finished only once the history is checked and current authority is settled.

pub mod component_restore;
pub mod finalisation;
pub mod staging;

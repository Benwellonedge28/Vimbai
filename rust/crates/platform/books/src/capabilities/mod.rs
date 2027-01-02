//! What a Book can do: each capability has a versioned id, an owner that supports it, a product policy that offers it
//! to some profiles, and current authority to use it, and these stay four separate questions. All six profiles use the
//! one engine; an older or unknown Book type is unresolved and never defaults to Personal.

pub mod activation;
pub mod availability;
pub mod compatibility;
pub mod constraints;
pub mod deactivation;
pub mod definition;
pub mod dependencies;
pub mod entitlements;
pub mod registry;
pub mod resolution;
pub mod validation;

#![forbid(unsafe_code)]
//! Languages, the way each writes numbers and amounts, and messages in each language.
//!
//! Presentation never changes a value. An amount is given as exact text and shown with every digit; a number read back is exact
//! text or a typed failure, never a guess. A language is data: adding one adds rows, not code. Nothing here reads a clock, a file,
//! the network or the system's own language.

mod foundation;

pub mod formatting;
pub mod locales;
pub mod messages;
pub mod negotiation;
pub mod parsing;
pub mod providers;

pub use foundation::errors::InternationalisationError;
pub use foundation::types::Figure;

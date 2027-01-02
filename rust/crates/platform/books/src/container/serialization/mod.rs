//! Writing and reading a container's structured parts: canonical JSON, so the same content gives the same bytes and the
//! same digest everywhere, and records one per line.

pub mod canonical;
pub mod decoder;
pub mod encoder;
pub mod records;
pub mod validation;

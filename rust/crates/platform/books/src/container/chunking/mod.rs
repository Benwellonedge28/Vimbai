//! Cutting a segment into chunks of a fixed size, each numbered and hashed, so a reader can check and resume chunk by
//! chunk.

pub mod addressing;
pub mod boundaries;
pub mod chunk;
pub mod sequence;
pub mod validation;

/// The chunk size this engine writes.
pub const CHUNK_SIZE: usize = 64 * 1024;

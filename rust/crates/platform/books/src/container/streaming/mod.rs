//! Reading and writing containers a piece at a time, so a large Book never has to sit in memory whole: bounded buffers,
//! cancellation between chunks, resuming from the last checked chunk, and going straight to one segment.

pub mod buffering;
pub mod cancellation;
pub mod random_access;
pub mod reader;
pub mod resumable;
pub mod writer;

//! Writing a container: stage each segment, write the manifest and the chunks, finish with the container digest, and
//! publish only once a durable receipt came back for exactly those bytes.

pub mod atomic_publication;
pub mod creation;
pub mod finalisation;
pub mod segment_writer;
pub mod staging;

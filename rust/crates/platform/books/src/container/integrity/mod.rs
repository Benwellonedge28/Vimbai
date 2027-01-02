//! Checking a container's integrity at every level: each chunk, each segment, the manifest, the whole container, and
//! that nothing the manifest names is missing.

pub mod chunk_integrity;
pub mod completeness;
pub mod container_integrity;
pub mod manifest_integrity;
pub mod segment_integrity;

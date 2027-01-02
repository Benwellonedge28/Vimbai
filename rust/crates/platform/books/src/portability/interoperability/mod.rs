//! Working with other formats and systems: the format profiles Books reads and writes, how fields map, references to
//! records kept elsewhere, and what a compatibility report may claim: the labels and fields actually seen, separately
//! from any migration being finished.

pub mod compatibility;
pub mod external_references;
pub mod format_profiles;
pub mod mappings;

//! The register: every place, relationship and code of one edition, checked together and never changed after.

mod lookup;
#[path = "registry.rs"]
mod register;
mod registry_builder;
mod snapshots;

pub use lookup::CodeMatch;
pub use register::{bundled, JurisdictionRegistry, BUNDLED_EDITION};
pub use registry_builder::RegistryBuilder;
pub use snapshots::RegistrySnapshotId;

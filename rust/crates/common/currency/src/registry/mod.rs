//! The register of currencies: read-only once built, so any number of readers may share it.

mod builder;
mod lookup;
#[path = "registry.rs"]
mod register;
mod snapshots;

pub use builder::RegistryBuilder;
pub use lookup::CurrencyQuery;
pub use register::{bundled, CurrencyRegistry};
pub use snapshots::RegistrySnapshotId;

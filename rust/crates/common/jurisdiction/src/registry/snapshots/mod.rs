//! Naming one exact state of the register.

mod snapshot_id;

pub(super) use snapshot_id::digest_of;
pub use snapshot_id::RegistrySnapshotId;

//! Which units a register holds, told in one word.

mod snapshot_id;

pub(super) use snapshot_id::digest_of;
pub use snapshot_id::RegistrySnapshotId;

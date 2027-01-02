//! A copy by its registered id, its partition and its generation.

use crate::distributed_verification::partition_reference::Partition;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Replica {
    pub id: String,
    pub partition: Partition,
    pub generation: u64,
}

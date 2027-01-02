//! A copy read at a cut, with the isolation it gave. A copy whose state is not known does not count toward the cut.

use crate::snapshots::consistency_level::Level;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplicaRead {
    pub replica: String,
    pub cut: Option<u64>,
    pub level: Level,
}

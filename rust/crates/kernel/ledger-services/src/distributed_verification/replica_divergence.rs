//! Where two copies differ, as positions, without saying which is right.

use crate::distributed_verification::conflicting_segments::conflicts;

pub fn differing(one: &[(u64, String)], two: &[(u64, String)]) -> Vec<u64> {
    conflicts(one, two)
}

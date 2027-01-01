//! Whether every partition of a subsidiary ledger was read. A comparison with the control account is complete only when it was.

use crate::foundation::completeness::Completeness;

pub fn partitions(expected: &[&str], read: &[&str]) -> Completeness {
    if expected.iter().all(|one| read.contains(one)) {
        Completeness::Complete
    } else {
        Completeness::Partial
    }
}

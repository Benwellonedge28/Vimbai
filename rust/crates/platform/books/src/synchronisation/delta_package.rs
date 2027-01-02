//! A delta package: the changes since a checkpoint, carried in a Book container so each part is checked like any other.

use serde_json::{json, Value};

use super::component_changes::Change;
use crate::container::segments::records;
use crate::errors::BookError;

pub fn rows(changes: &[Change]) -> Vec<Value> {
    changes.iter().map(|one| json!({"id": one.operation, "component": one.component, "sequence": one.sequence})).collect()
}

pub fn segment(
    changes: &[Change],
) -> Result<
    (
        crate::container::segments::descriptor::SegmentDescriptor,
        Vec<u8>,
    ),
    BookError,
> {
    records::build(
        "delta",
        &rows(changes),
        crate::container::chunking::CHUNK_SIZE,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_delta_is_a_checked_segment() {
        let (descriptor, bytes) = segment(&[Change {
            component: "ledger".into(),
            sequence: 4,
            operation: "op-4".into(),
        }])
        .unwrap();
        assert_eq!(descriptor.sha256, vimbai_common::hash::sha256_hex(&bytes));
    }
}

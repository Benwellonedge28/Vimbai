//! A records segment: a component's records, one canonical line each.

use serde_json::Value;

use super::descriptor::{Kind, SegmentDescriptor};
use crate::container::serialization::records;
use crate::errors::BookError;

pub fn build(
    component: &str,
    rows: &[Value],
    chunk_size: usize,
) -> Result<(SegmentDescriptor, Vec<u8>), BookError> {
    let bytes = records::write(rows)?;
    let descriptor = SegmentDescriptor::describe(
        &format!("{component}.records"),
        Kind::Records,
        component,
        &bytes,
        chunk_size,
    )?;
    Ok((descriptor, bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn records_become_a_described_segment() {
        let (descriptor, bytes) = build("ledger", &[json!({"id": "e1"})], 1024).unwrap();
        assert_eq!(descriptor.id, "ledger.records");
        assert_eq!(records::read(&bytes).unwrap(), [json!({"id": "e1"})]);
    }
}

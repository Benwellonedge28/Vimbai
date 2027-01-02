//! A records segment: one canonical JSON record per line, in the order written.

use serde_json::Value;

use super::{decoder, encoder};
use crate::errors::BookError;

pub fn write(records: &[Value]) -> Result<Vec<u8>, BookError> {
    let mut out = Vec::new();
    for record in records {
        out.extend(encoder::encode(record)?);
        out.push(b'\n');
    }
    Ok(out)
}

pub fn read(bytes: &[u8]) -> Result<Vec<Value>, BookError> {
    bytes
        .split(|byte| *byte == b'\n')
        .filter(|line| !line.is_empty())
        .map(decoder::decode)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn records_round_trip_in_order() {
        let records = vec![
            json!({"id": "e1", "amount": "10.00"}),
            json!({"id": "e2", "amount": "5.50"}),
        ];
        assert_eq!(read(&write(&records).unwrap()).unwrap(), records);
    }
}

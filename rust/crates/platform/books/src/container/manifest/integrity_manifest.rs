//! The integrity record over a container: the manifest's digest and each segment's, in order. A container is as sound
//! as this record says only once each part has been hashed again.

use serde_json::{json, Value};

use super::Manifest;
use crate::errors::BookError;

pub fn record(manifest: &Manifest) -> Result<Value, BookError> {
    Ok(json!({
        "manifest_sha256": vimbai_common::hash::sha256_hex(&manifest.to_bytes()?),
        "segments": manifest.segments.iter().map(|segment| json!({"id": segment.id, "sha256": segment.sha256})).collect::<Vec<_>>(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::container::manifest::sample;

    #[test]
    fn the_record_names_every_segment() {
        let record = record(&sample()).unwrap();
        assert_eq!(record["segments"].as_array().unwrap().len(), 1);
        assert_eq!(record["manifest_sha256"].as_str().unwrap().len(), 64);
    }
}

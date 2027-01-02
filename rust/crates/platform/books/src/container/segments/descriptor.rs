//! A segment's descriptor, as the manifest lists it: its id, kind, component, codec, length, digest and the digest of
//! each chunk.

use serde_json::{json, Value};

use crate::container::chunking::sequence;
use crate::container::compression::profiles::Codec;
use crate::errors::BookError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Records,
    Binary,
    Index,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Records => "records",
            Kind::Binary => "binary",
            Kind::Index => "index",
        }
    }

    pub fn parse(name: &str) -> Result<Self, BookError> {
        match name {
            "records" => Ok(Kind::Records),
            "binary" => Ok(Kind::Binary),
            "index" => Ok(Kind::Index),
            other => Err(BookError::UnsupportedEdition(format!(
                "{other} is not a segment kind this version reads."
            ))),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SegmentDescriptor {
    pub id: String,
    pub kind: Kind,
    pub component: String,
    pub codec: Codec,
    pub length: usize,
    pub sha256: String,
    pub chunks: Vec<String>,
    /// Length of each chunk as stored, in order.
    pub chunk_lengths: Vec<usize>,
}

impl SegmentDescriptor {
    /// Describe a segment's bytes, cut into chunks of `size`.
    pub fn describe(
        id: &str,
        kind: Kind,
        component: &str,
        bytes: &[u8],
        size: usize,
    ) -> Result<Self, BookError> {
        let chunks = sequence::cut(id, bytes, size)?;
        Ok(SegmentDescriptor {
            id: id.to_owned(),
            kind,
            component: component.to_owned(),
            codec: Codec::Stored,
            length: bytes.len(),
            sha256: vimbai_common::hash::sha256_hex(bytes),
            chunk_lengths: chunks.iter().map(|chunk| chunk.bytes.len()).collect(),
            chunks: chunks.into_iter().map(|chunk| chunk.sha256).collect(),
        })
    }

    pub fn to_json(&self) -> Value {
        json!({
            "id": self.id,
            "kind": self.kind.name(),
            "component": self.component,
            "codec": self.codec.name(),
            "length": self.length,
            "sha256": self.sha256,
            "chunks": self.chunks,
            "chunk_lengths": self.chunk_lengths,
        })
    }

    pub fn from_json(value: &Value) -> Result<Self, BookError> {
        let text = |key: &str| {
            value
                .get(key)
                .and_then(Value::as_str)
                .map(str::to_owned)
                .ok_or_else(|| BookError::InvalidDescriptor(format!("A segment has no {key}.")))
        };
        let number = |value: &Value| value.as_u64().and_then(|one| usize::try_from(one).ok());
        let list = |key: &str| {
            value
                .get(key)
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
        };
        Ok(SegmentDescriptor {
            id: text("id")?,
            kind: Kind::parse(&text("kind")?)?,
            component: text("component")?,
            codec: Codec::parse(&text("codec")?)?,
            length: value
                .get("length")
                .and_then(number)
                .ok_or_else(|| BookError::InvalidDescriptor("A segment has no length.".into()))?,
            sha256: text("sha256")?,
            chunks: list("chunks")
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect(),
            chunk_lengths: list("chunk_lengths").iter().filter_map(number).collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_descriptor_round_trips_through_the_manifest() {
        let described =
            SegmentDescriptor::describe("ledger.records", Kind::Records, "ledger", b"abcdef", 4)
                .unwrap();
        assert_eq!(described.chunks.len(), 2);
        assert_eq!(described.chunk_lengths, [4, 2]);
        assert_eq!(
            SegmentDescriptor::from_json(&described.to_json()).unwrap(),
            described
        );
        assert!(Kind::parse("video").is_err());
    }
}

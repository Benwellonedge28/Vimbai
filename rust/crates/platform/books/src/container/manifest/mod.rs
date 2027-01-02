//! The container's manifest: the Book it carries, the components and their dependencies, the segments with their
//! digests, and the integrity record over all of it. The manifest is written in canonical form, so its digest names
//! the container.

use serde_json::{json, Value};

use crate::container::format::version::{Version, CURRENT};
use crate::container::segments::descriptor::SegmentDescriptor;
use crate::container::serialization::{decoder, encoder};
use crate::errors::BookError;

pub mod book_manifest;
pub mod component_manifest;
pub mod dependency_manifest;
pub mod integrity_manifest;
pub mod segment_manifest;
pub mod validation;

use book_manifest::BookManifest;

/// The parts of a manifest, in canonical order.
const MANIFEST_KEYS: [&str; 6] = [
    "book",
    "components",
    "dependencies",
    "features",
    "format",
    "segments",
];
use component_manifest::ComponentEntry;
use dependency_manifest::Dependency;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Manifest {
    pub version: Version,
    pub features: Vec<String>,
    pub book: BookManifest,
    pub components: Vec<ComponentEntry>,
    pub dependencies: Vec<Dependency>,
    pub segments: Vec<SegmentDescriptor>,
}

impl Manifest {
    pub fn new(
        book: BookManifest,
        components: Vec<ComponentEntry>,
        dependencies: Vec<Dependency>,
        segments: Vec<SegmentDescriptor>,
    ) -> Self {
        Manifest {
            version: CURRENT,
            features: vec!["chunks.v1".into(), "compression.stored".into()],
            book,
            components,
            dependencies,
            segments,
        }
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, BookError> {
        encoder::encode(&json!({
            "format": {"major": self.version.major, "minor": self.version.minor},
            "features": self.features,
            "book": self.book.to_json(),
            "components": self.components.iter().map(ComponentEntry::to_json).collect::<Vec<_>>(),
            "dependencies": self.dependencies.iter().map(Dependency::to_json).collect::<Vec<_>>(),
            "segments": self.segments.iter().map(SegmentDescriptor::to_json).collect::<Vec<_>>(),
        }))
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, BookError> {
        let value = decoder::decode(bytes)?;
        // every part is named, and nothing else: a missing list is not an empty one, and an unknown key is not ignored
        let keys: Vec<&str> = value
            .as_object()
            .map(|map| map.keys().map(String::as_str).collect())
            .unwrap_or_default();
        if keys != MANIFEST_KEYS {
            return Err(BookError::InvalidDescriptor(
                "The manifest does not have exactly the parts this format names.".into(),
            ));
        }
        if ["components", "dependencies", "features", "segments"]
            .iter()
            .any(|key| value.get(*key).and_then(Value::as_array).is_none())
        {
            return Err(BookError::InvalidDescriptor(
                "A manifest list is not a list.".into(),
            ));
        }
        let list = |key: &str| {
            value
                .get(key)
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
        };
        let number = |key: &str| {
            value
                .get("format")
                .and_then(|format| format.get(key))
                .and_then(Value::as_u64)
                .and_then(|one| u16::try_from(one).ok())
        };
        let version = match (number("major"), number("minor")) {
            (Some(major), Some(minor)) => Version { major, minor },
            _ => {
                return Err(BookError::InvalidDescriptor(
                    "The manifest has no format version.".into(),
                ))
            }
        };
        version.readable()?;
        let manifest = Manifest {
            version,
            features: list("features")
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect(),
            book: BookManifest::from_json(value.get("book").unwrap_or(&Value::Null))?,
            components: list("components")
                .iter()
                .map(ComponentEntry::from_json)
                .collect::<Result<_, _>>()?,
            dependencies: list("dependencies")
                .iter()
                .map(Dependency::from_json)
                .collect::<Result<_, _>>()?,
            segments: list("segments")
                .iter()
                .map(SegmentDescriptor::from_json)
                .collect::<Result<_, _>>()?,
        };
        // what was read has to write back to exactly the same bytes, so no part of the manifest goes unread
        if manifest.to_bytes()? != bytes {
            return Err(BookError::InvalidDescriptor(
                "The manifest holds something this format does not read.".into(),
            ));
        }
        Ok(manifest)
    }
}

#[cfg(test)]
pub(crate) fn sample() -> Manifest {
    use crate::container::segments::descriptor::Kind;
    let segment = SegmentDescriptor::describe(
        "ledger.records",
        Kind::Records,
        "ledger",
        b"{\"id\":\"e1\"}\n",
        8,
    )
    .unwrap();
    Manifest::new(
        book_manifest::sample(),
        vec![ComponentEntry {
            id: "ledger".into(),
            schema_version: 2,
        }],
        vec![],
        vec![segment],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_manifest_round_trips_in_canonical_form() {
        let manifest = sample();
        let bytes = manifest.to_bytes().unwrap();
        assert_eq!(Manifest::from_bytes(&bytes).unwrap(), manifest);
    }

    #[test]
    fn a_missing_or_misnamed_part_is_refused() {
        let text = String::from_utf8(sample().to_bytes().unwrap()).unwrap();
        let misnamed = text.replace("\"dependencies\"", "\"dependencie,\"");
        assert!(Manifest::from_bytes(misnamed.as_bytes()).is_err());
    }
}

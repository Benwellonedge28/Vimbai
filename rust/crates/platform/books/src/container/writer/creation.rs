//! Creating a container's bytes from a manifest and its staged segments: header, manifest, chunks, then the digest.

use super::finalisation;
use super::segment_writer;
use super::staging::Staged;
use crate::container::chunking::CHUNK_SIZE;
use crate::container::format::encoding;
use crate::container::format::identifier::MAGIC;
use crate::container::manifest::validation;
use crate::container::manifest::Manifest;
use crate::errors::BookError;

pub fn create(manifest: &Manifest, staged: &Staged) -> Result<Vec<u8>, BookError> {
    create_with(manifest, staged, CHUNK_SIZE)
}

pub fn create_with(
    manifest: &Manifest,
    staged: &Staged,
    chunk_size: usize,
) -> Result<Vec<u8>, BookError> {
    validation::check(manifest)?;
    let manifest_bytes = manifest.to_bytes()?;
    let mut out = Vec::with_capacity(manifest_bytes.len() + 128);
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&manifest.version.to_bytes());
    out.extend_from_slice(&encoding::u32_le(manifest_bytes.len())?);
    out.extend_from_slice(&manifest_bytes);
    for descriptor in &manifest.segments {
        let bytes = staged.bytes.get(&descriptor.id).ok_or_else(|| {
            BookError::IncompleteEvidence(format!("Segment {} was not staged.", descriptor.id))
        })?;
        segment_writer::write(descriptor, bytes, chunk_size, None, &mut out)?;
    }
    Ok(finalisation::finish(out))
}

#[cfg(test)]
pub(crate) fn sample_container() -> (Manifest, Vec<u8>) {
    let manifest = crate::container::manifest::sample();
    let mut staged = Staged::default();
    staged
        .add(manifest.segments[0].clone(), b"{\"id\":\"e1\"}\n".to_vec())
        .unwrap();
    let bytes = create_with(&manifest, &staged, 8).unwrap();
    (manifest, bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_container_starts_with_magic_and_ends_with_its_digest() {
        let (_, bytes) = sample_container();
        assert!(bytes.starts_with(MAGIC));
        assert!(crate::container::integrity::container_integrity::check(&bytes).is_ok());
        let manifest = crate::container::manifest::sample();
        assert!(create_with(&manifest, &Staged::default(), 8).is_err());
    }
}

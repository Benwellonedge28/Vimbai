//! Opening a container: check its digest, its version and its manifest, and find where its chunks start.

use crate::container::format::encoding;
use crate::container::format::version::Version;
use crate::container::integrity::container_integrity;
use crate::container::manifest::validation;
use crate::container::manifest::Manifest;
use crate::errors::BookError;

pub struct Opened<'a> {
    pub manifest: Manifest,
    pub manifest_bytes: &'a [u8],
    /// The chunk bytes of every segment, in manifest order.
    pub body: &'a [u8],
}

pub fn open(container: &[u8]) -> Result<Opened<'_>, BookError> {
    let whole = container_integrity::check(container)?;
    if !super::recognition::is_container(whole) {
        return Err(BookError::InvalidDescriptor(
            "This is not a Book container.".into(),
        ));
    }
    let version_bytes: [u8; 4] = whole
        .get(6..10)
        .and_then(|slice| slice.try_into().ok())
        .ok_or_else(|| {
            BookError::IncompleteEvidence("The container ends inside its header.".into())
        })?;
    Version::from_bytes(version_bytes).readable()?;
    let length = encoding::read_u32_le(whole.get(10..).unwrap_or_default())?;
    let manifest_bytes = whole.get(14..14 + length).ok_or_else(|| {
        BookError::IncompleteEvidence("The container ends inside its manifest.".into())
    })?;
    let manifest = Manifest::from_bytes(manifest_bytes)?;
    validation::check(&manifest)?;
    Ok(Opened {
        manifest,
        manifest_bytes,
        body: &whole[14 + length..],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::container::writer::creation::sample_container;

    #[test]
    fn a_written_container_opens_and_a_damaged_one_does_not() {
        let (manifest, bytes) = sample_container();
        assert_eq!(open(&bytes).unwrap().manifest, manifest);
        let mut damaged = bytes.clone();
        damaged[20] ^= 1;
        assert!(open(&damaged).is_err());
        assert!(open(&bytes[..bytes.len() - 1]).is_err());
    }
}

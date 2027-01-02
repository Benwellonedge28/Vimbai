//! Whether a package can be imported: its header and manifest read, and every segment is there and intact. Records a
//! readable manifest names but the package lacks are not imported as if present.

use std::collections::BTreeMap;

use crate::container::reader::{extraction, opening};
use crate::errors::BookError;

pub fn importable(container: &[u8]) -> Result<BTreeMap<String, Vec<u8>>, BookError> {
    extraction::extract(&opening::open(container)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::container::writer::creation::sample_container;

    #[test]
    fn a_readable_manifest_with_missing_records_is_not_importable() {
        let (manifest, bytes) = sample_container();
        assert!(importable(&bytes).is_ok());
        let manifest_end = 14 + manifest.to_bytes().unwrap().len();
        let mut cut = bytes[..manifest_end].to_vec();
        cut.extend(crate::container::integrity::container_integrity::trailer_for(&cut));
        assert!(importable(&cut).is_err());
    }
}

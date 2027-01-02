//! Random edits to a manifest. The parser never panics: an edit is either refused, or read as the different manifest it
//! now is. A container carrying an edited manifest is refused, because its digest no longer matches.

use vimbai_books::container::manifest::Manifest;
use vimbai_books::container::reader::opening;

use crate::support::*;
use crate::Lcg;

#[test]
fn edited_manifests_are_refused_or_read_as_what_they_now_say() {
    let (manifest, container_bytes) = container(
        "b",
        legacy("nonprofit"),
        &[("ledger", journal("b", "u", 2))],
        2,
    );
    let bytes = manifest.to_bytes().unwrap();
    assert_eq!(Manifest::from_bytes(&bytes).unwrap(), manifest);
    let mut rng = Lcg(11);
    for _ in 0..300 {
        let mut edited = bytes.clone();
        let at = rng.below(edited.len());
        edited[at] = b" {}[],:\"0az"[rng.below(11)];
        if edited == bytes {
            continue;
        }
        if let Ok(read) = Manifest::from_bytes(&edited) {
            assert_ne!(
                read,
                manifest,
                "edit at {at}: {}",
                String::from_utf8_lossy(&edited)
            );
        }
        let mut carried = container_bytes.clone();
        carried[14 + at] = edited[at];
        assert!(opening::open(&carried).is_err());
    }
}

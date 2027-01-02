//! A container that claims more than it holds, or holds more than it names, is refused with nothing imported.

use vimbai_books::container::integrity::container_integrity::trailer_for;
use vimbai_books::portability::import::compatibility::importable;

use crate::support::*;

#[test]
fn extra_bytes_or_a_lying_manifest_import_nothing() {
    let (_, bytes) = container("b", legacy("group"), &[("ledger", journal("b", "u", 3))], 3);
    let body = &bytes[..bytes.len() - 64];
    let mut padded = body.to_vec();
    padded.extend_from_slice(b"smuggled");
    padded.extend(trailer_for(&padded));
    assert!(importable(&padded).is_err());

    let mut short = body[..body.len() - 5].to_vec();
    short.extend(trailer_for(&short));
    assert!(importable(&short).is_err());
    assert!(importable(&bytes).is_ok());
}

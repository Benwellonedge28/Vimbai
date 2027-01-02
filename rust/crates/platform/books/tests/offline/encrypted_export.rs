//! An export made offline with no answer from the protection owner is not protected and opens nowhere.

use vimbai_books::container::encryption::validation::{importable, Checks};

#[test]
fn an_export_without_protection_evidence_is_not_importable() {
    let checks = Checks {
        structurally_complete: true,
        provider_opened_every_chunk: false,
        owner_allows_access: true,
    };
    assert!(importable(checks).is_err());
}

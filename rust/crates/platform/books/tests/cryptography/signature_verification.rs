//! A verifier's result for package P at edition 1 does not verify P at edition 2.

use vimbai_books::verification::signature_verification::check;

#[test]
fn a_result_for_another_edition_does_not_verify() {
    assert!(!check("P", 2, Some(("P", 1, true))).passed);
}

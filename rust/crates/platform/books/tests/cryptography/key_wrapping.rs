//! A slot without the key owner's result is not wrapped.

use vimbai_books::container::key_envelopes::key_reference::KeyReference;
use vimbai_books::container::key_envelopes::wrapping::record;
use vimbai_books::contracts::Outcome;

#[test]
fn an_absent_owner_result_is_unqualified() {
    let absent: Outcome<KeyReference> = Outcome::Unresolved("no provider result".into());
    assert!(record("vbook-1", "S1", &absent).is_err());
}

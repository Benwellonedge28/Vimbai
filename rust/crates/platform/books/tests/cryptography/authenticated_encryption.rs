//! A chunk sealed under one context does not open under another edition or package.

use vimbai_books::container::encryption::authenticated_data::for_chunk;
use vimbai_books::container::encryption::context::Context;

#[test]
fn another_context_binds_different_data() {
    let expected = Context::new("vbook-1", 2, 1).unwrap();
    let observed = Context::new("vbook-1", 1, 1).unwrap();
    assert_ne!(
        for_chunk(&expected, "ledger", 0),
        for_chunk(&observed, "ledger", 0)
    );
}

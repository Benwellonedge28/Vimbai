//! What a container shows without being opened carries no names, owners, amounts or members.

use serde_json::json;
use vimbai_books::container::envelope::public_metadata::{leaks, public};
use vimbai_books::security::sensitive_metadata::strip;

#[test]
fn nothing_private_shows_outside() {
    assert!(!leaks(&public("vbook-1", "b", "2027-01-02")));
    let shown = strip(
        &json!({"book_id": "b", "owner": "Rudo", "members": ["a"], "balance_amount": "100.00"}),
    );
    assert_eq!(shown, json!({"book_id": "b"}));
}

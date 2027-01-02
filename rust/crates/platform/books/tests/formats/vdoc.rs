//! Documents carry their Book. Two receipts with the same citation and amounts but from different Books are different
//! documents, even when they render the same.

use vimbai_books::components::document_component::compatibility::find;
use vimbai_books::components::document_component::Document;

#[test]
fn swapped_source_books_are_not_the_same_documents() {
    let digest = vimbai_common::hash::sha256_hex(b"receipt 25.00");
    let a = Document {
        id: "doc-1".into(),
        book: "a".into(),
        label: "Receipt 17".into(),
        edition: 1,
        sha256: digest.clone(),
    };
    let b = Document {
        id: "doc-2".into(),
        book: "b".into(),
        label: "Receipt 17".into(),
        edition: 1,
        sha256: digest,
    };
    let documents = [a, b];
    assert!(find(&documents, "a", "doc-2").is_none());
    assert!(find(&documents, "a", "doc-1").is_some());
}

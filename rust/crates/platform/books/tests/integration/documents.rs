//! Two files called receipt.pdf in Books A and B: A's inventory holds only A's.

use vimbai_books::components::document_component::inventory::inventory;
use vimbai_books::components::document_component::Document;

#[test]
fn each_book_sees_only_its_own_receipt() {
    let doc = |id: &str, book: &str| Document {
        id: id.into(),
        book: book.into(),
        label: "receipt.pdf".into(),
        edition: 1,
        sha256: "0".repeat(64),
    };
    assert_eq!(
        inventory(&[doc("d-a", "A"), doc("d-b", "B")], "A"),
        [("d-a".to_string(), 1)]
    );
}

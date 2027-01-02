//! Finding an older document: by its id and Book. A new Company cannot reach an old Hustle's document by its label.

use super::Document;

pub fn find<'a>(documents: &'a [Document], book: &str, id: &str) -> Option<&'a Document> {
    documents
        .iter()
        .find(|one| one.book == book && one.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::document_component::receipt;

    #[test]
    fn a_label_in_another_book_finds_nothing() {
        let documents = [receipt(b"x")];
        assert!(find(&documents, "b", "doc-1").is_some());
        assert!(find(&documents, "company", "doc-1").is_none());
        assert!(find(&documents, "b", "Receipt").is_none());
    }
}

//! The documents a Book holds, by id and edition.

use super::Document;

pub fn inventory(documents: &[Document], book: &str) -> Vec<(String, u32)> {
    documents
        .iter()
        .filter(|one| one.book == book)
        .map(|one| (one.id.clone(), one.edition))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::document_component::receipt;

    #[test]
    fn the_inventory_is_per_book() {
        assert_eq!(inventory(&[receipt(b"x")], "b").len(), 1);
        assert!(inventory(&[receipt(b"x")], "c").is_empty());
    }
}

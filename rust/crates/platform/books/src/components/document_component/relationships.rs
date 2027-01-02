//! Which records a document is attached to, by id.

use super::Document;

pub fn attached_to<'a>(links: &'a [(String, String)], document: &Document) -> Vec<&'a str> {
    links
        .iter()
        .filter(|(doc, _)| *doc == document.id)
        .map(|(_, record)| record.as_str())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::document_component::receipt;

    #[test]
    fn links_are_by_document_id() {
        let links = [
            ("doc-1".to_string(), "invoice-7".to_string()),
            ("doc-2".to_string(), "bill-1".to_string()),
        ];
        assert_eq!(attached_to(&links, &receipt(b"x")), ["invoice-7"]);
    }
}

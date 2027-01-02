//! A portable package's descriptor: the Book, the source edition and the components it says it carries. Describing a
//! package is not exporting or importing it.

use crate::foundation::identity::BookId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Package {
    pub book: BookId,
    pub source_edition: u32,
    pub components: Vec<String>,
    pub container_id: Option<String>,
}

impl Package {
    /// Whether the package has been written. Only once a container holds it.
    pub fn written(&self) -> bool {
        self.container_id.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_descriptor_alone_is_not_an_export() {
        let package = Package {
            book: BookId::parse("b").unwrap(),
            source_edition: 3,
            components: vec!["ledger".into()],
            container_id: None,
        };
        assert!(!package.written());
    }
}

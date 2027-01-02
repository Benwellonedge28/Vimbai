//! The documents component: receipts, invoices and other files a Book keeps, each at an edition with its digest. Its
//! snapshot, export and import carry the exact bytes; a document is found by its id, never by its label.

pub mod compatibility;
pub mod descriptor;
pub mod export;
pub mod import;
pub mod integrity;
pub mod inventory;
pub mod relationships;
pub mod snapshot;

/// One document as the component holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Document {
    pub id: String,
    pub book: String,
    pub label: String,
    pub edition: u32,
    pub sha256: String,
}

#[cfg(test)]
pub(crate) fn receipt(bytes: &[u8]) -> Document {
    Document {
        id: "doc-1".into(),
        book: "b".into(),
        label: "Receipt".into(),
        edition: 1,
        sha256: vimbai_common::hash::sha256_hex(bytes),
    }
}

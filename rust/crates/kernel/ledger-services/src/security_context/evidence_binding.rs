//! A permission cited for a document holds for that document's revision.

pub fn covers(cited_revision: u64, document_revision: u64) -> bool {
    cited_revision == document_revision
}

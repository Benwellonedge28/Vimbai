//! The revision and content the caller expected are the ones stored.

use crate::lifecycle::document_revision::DocumentRevision;

pub fn as_expected(expected: &DocumentRevision, stored: &DocumentRevision) -> bool {
    expected == stored
}

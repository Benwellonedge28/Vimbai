//! An approval is for this document at this content.

use crate::lifecycle::document_revision::DocumentRevision;
use crate::lifecycle::revision_binding::still_holds;

pub fn current(approved: Option<&DocumentRevision>, now: &DocumentRevision) -> bool {
    approved.is_some_and(|given| still_holds(given, now))
}

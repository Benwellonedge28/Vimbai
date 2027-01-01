//! A history read without some of its evidence is partial. Evidence that could not be read is not evidence that nothing happened.

use crate::foundation::completeness::Completeness;

pub fn of(sources_read: usize, sources_needed: usize) -> Completeness {
    if sources_read >= sources_needed {
        Completeness::Complete
    } else {
        Completeness::Partial
    }
}

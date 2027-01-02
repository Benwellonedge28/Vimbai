//! Schema versions of a component's data in a Book. Data at a version the component no longer reads is kept and named;
//! it is not read as the current version.

use super::descriptor::ComponentDescriptor;
use crate::errors::BookError;

pub fn readable(descriptor: &ComponentDescriptor, version: u32) -> Result<(), BookError> {
    if descriptor.reads_version(version) {
        Ok(())
    } else {
        Err(BookError::UnsupportedEdition(format!(
            "{} data at schema version {version} is kept but not read here.",
            descriptor.id
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::descriptor::ledger;

    #[test]
    fn an_unread_version_is_named() {
        assert!(readable(&ledger(), 2).is_ok());
        assert_eq!(
            readable(&ledger(), 5).unwrap_err().message(),
            "ledger data at schema version 5 is kept but not read here."
        );
    }
}

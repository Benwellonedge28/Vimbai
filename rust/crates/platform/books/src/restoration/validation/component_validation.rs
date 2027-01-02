//! Each restored component is at a schema version this engine reads.

use crate::components::descriptor::ComponentDescriptor;
use crate::components::schema_versions;
use crate::errors::BookError;

pub fn check(descriptor: &ComponentDescriptor, restored_version: u32) -> Result<(), BookError> {
    schema_versions::readable(descriptor, restored_version)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::descriptor::ledger;

    #[test]
    fn an_unread_version_fails_validation() {
        assert!(check(&ledger(), 2).is_ok());
        assert!(check(&ledger(), 9).is_err());
    }
}

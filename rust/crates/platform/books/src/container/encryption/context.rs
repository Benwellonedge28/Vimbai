//! The context a package is protected under: its id, its content edition and the provider policy revision. Every part
//! is required; a missing part is not a wildcard.

use crate::errors::BookError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Context {
    pub package: String,
    pub edition: u32,
    pub policy_revision: u32,
}

impl Context {
    pub fn new(package: &str, edition: u32, policy_revision: u32) -> Result<Self, BookError> {
        if package.trim().is_empty() || edition == 0 || policy_revision == 0 {
            return Err(BookError::InvalidDescriptor(
                "A protection context names its package, edition and policy revision.".into(),
            ));
        }
        Ok(Context {
            package: package.to_owned(),
            edition,
            policy_revision,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_context_missing_a_part_is_refused() {
        assert!(Context::new("vbook-1", 1, 1).is_ok());
        assert!(Context::new("", 1, 1).is_err());
        assert!(Context::new("vbook-1", 0, 1).is_err());
    }
}

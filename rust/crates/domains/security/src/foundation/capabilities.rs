//! Construct an exact runtime permission using the RBAC platform's representation.

use vimbai_rbac::Permission;

use super::{errors::SecurityError, validation::identifier};

pub(crate) fn exact_permission(resource: &str, action: &str) -> Result<Permission, SecurityError> {
    for part in [resource, action] {
        identifier(part)?;
        if part.contains(':') || part.contains('*') {
            return Err(SecurityError::InvalidIdentifier);
        }
    }
    Ok(Permission::new(resource, action))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn executor_permission_cannot_expand_into_a_pattern() {
        assert_eq!(
            exact_permission("journal", "post").unwrap().as_string(),
            "journal:post"
        );
        assert!(exact_permission("journal", "*").is_err());
        assert!(exact_permission("journal:post", "read").is_err());
        assert!(exact_permission(" journal", "post").is_err());
    }
}

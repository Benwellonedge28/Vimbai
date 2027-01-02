//! The Books a caller may use, for which action, until when. Past that time, nothing is allowed.

use crate::foundation::ServiceError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthorisedScope {
    pub books: Vec<String>,
    pub action: String,
    pub until: String,
}

impl AuthorisedScope {
    pub fn allows(&self, book: &str, action: &str, now: &str) -> Result<(), ServiceError> {
        if now > self.until.as_str()
            || action != self.action
            || !self.books.iter().any(|held| held == book)
        {
            return Err(ServiceError::OutOfScope);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_expired_scope_allows_nothing() {
        let scope = AuthorisedScope {
            books: vec!["b".into()],
            action: "read".into(),
            until: "2026-03-01T00:00:00Z".into(),
        };
        assert!(scope.allows("b", "read", "2026-02-28T10:00:00Z").is_ok());
        assert!(scope.allows("b", "read", "2026-03-02T10:00:00Z").is_err());
        assert!(scope
            .allows("other", "read", "2026-02-28T10:00:00Z")
            .is_err());
        assert!(scope.allows("b", "write", "2026-02-28T10:00:00Z").is_err());
    }
}

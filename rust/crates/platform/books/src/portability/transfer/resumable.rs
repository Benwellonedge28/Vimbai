//! Resuming a transfer. The resume point applies only to the same staged package; another package of the same size is
//! not a continuation.

pub fn may_resume(staged_container: &str, offered_container: &str) -> bool {
    staged_container == offered_container
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_substituted_package_cannot_resume() {
        assert!(may_resume("vbook-1", "vbook-1"));
        assert!(!may_resume("vbook-1", "vbook-9"));
    }
}

//! Verifying that a Book can be recovered. Only a check of the actual data answers that; what a provider says about
//! its copy (its size, its date, that it exists) does not.

use super::Outcome;

/// What was checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Evidence {
    /// The data was read back and its digest matched.
    DataRead { sha256: String },
    /// Only the provider's metadata was seen.
    MetadataOnly,
}

pub trait VerificationProvider {
    fn check(&self, copy: &str) -> Outcome<Evidence>;
}

/// Whether the copy is shown to be recoverable: only when its data was read and matched `expected`.
pub fn recoverable<P: VerificationProvider + ?Sized>(
    provider: &P,
    copy: &str,
    expected_sha256: &str,
) -> bool {
    matches!(provider.check(copy).qualified(), Some(Evidence::DataRead { sha256 }) if sha256 == expected_sha256)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Says(Evidence);
    impl VerificationProvider for Says {
        fn check(&self, _: &str) -> Outcome<Evidence> {
            Outcome::Qualified(self.0.clone())
        }
    }

    #[test]
    fn metadata_alone_does_not_show_recovery() {
        assert!(!recoverable(&Says(Evidence::MetadataOnly), "backup", "abc"));
        assert!(recoverable(
            &Says(Evidence::DataRead {
                sha256: "abc".into()
            }),
            "backup",
            "abc"
        ));
        assert!(!recoverable(
            &Says(Evidence::DataRead {
                sha256: "abd".into()
            }),
            "backup",
            "abc"
        ));
    }
}

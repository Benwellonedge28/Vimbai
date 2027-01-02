//! The protection profiles a container may declare. The profile is the provider's name for how it protected the
//! package; Books records it and never chooses a cipher.

use crate::errors::BookError;

/// Profiles this engine accepts from a provider.
pub const ACCEPTED: [&str; 1] = ["security.aead.v1"];

pub fn accept(profile: &str) -> Result<(), BookError> {
    if ACCEPTED.contains(&profile) {
        Ok(())
    } else {
        Err(BookError::UnsupportedEdition(format!(
            "The {profile} protection profile is not accepted here."
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_declared_profile_is_accepted() {
        assert!(accept("security.aead.v1").is_ok());
        assert!(accept("homemade").is_err());
    }
}

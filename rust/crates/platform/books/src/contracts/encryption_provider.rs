//! Protecting a Book's packages. Books never encrypts with a primitive of its own: it asks the protection owner and
//! takes its typed result, bound to the exact package and edition. With no provider, the outcome says so; it is not
//! quietly treated as protected.

use super::{bound_result, Binding, Outcome};

/// What the protection owner did to a package.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Protection {
    pub scheme: String,
    pub package_sha256: String,
}

pub trait EncryptionProvider {
    fn protect(&self, binding: &Binding, package: &[u8]) -> Outcome<(Binding, Protection)>;
}

/// Ask the owner, or say that no owner could be asked.
pub fn protect(
    provider: Option<&dyn EncryptionProvider>,
    binding: &Binding,
    package: &[u8],
) -> Outcome<Protection> {
    match provider {
        Some(provider) => bound_result(binding, &provider.protect(binding, package)),
        None => Outcome::Unavailable(
            "No protection provider is configured; the package is not protected.".into(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::identity::BookId;

    struct Owner;
    impl EncryptionProvider for Owner {
        fn protect(&self, binding: &Binding, package: &[u8]) -> Outcome<(Binding, Protection)> {
            let sha = vimbai_common::hash::sha256_hex(package);
            Outcome::Qualified((
                binding.clone(),
                Protection {
                    scheme: "owner".into(),
                    package_sha256: sha,
                },
            ))
        }
    }

    #[test]
    fn no_provider_is_said_and_never_read_as_protected() {
        let binding = Binding::new(&BookId::parse("b").unwrap(), 1);
        assert!(protect(Some(&Owner), &binding, b"p").is_qualified());
        assert!(matches!(
            protect(None, &binding, b"p"),
            Outcome::Unavailable(_)
        ));
    }
}

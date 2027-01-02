//! Signing a Book's packages, done by the signing owner. Books takes a typed result bound to the package edition; a
//! request that is still pending, or a partial result, is never signing evidence.

use super::{bound_result, Binding, Outcome};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signature {
    pub signer: String,
    pub reference: String,
    pub complete: bool,
}

pub trait SigningProvider {
    fn sign(&self, binding: &Binding, package_sha256: &str) -> Outcome<(Binding, Signature)>;
}

/// Signing evidence, only when the owner completed it for this package and edition.
pub fn evidence<P: SigningProvider + ?Sized>(
    provider: &P,
    binding: &Binding,
    package_sha256: &str,
) -> Outcome<Signature> {
    match bound_result(binding, &provider.sign(binding, package_sha256)) {
        Outcome::Qualified(signature) if signature.complete => Outcome::Qualified(signature),
        Outcome::Qualified(_) => {
            Outcome::Unqualified("The signature is requested but not complete.".into())
        }
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::identity::BookId;

    struct Pending;
    impl SigningProvider for Pending {
        fn sign(&self, binding: &Binding, _: &str) -> Outcome<(Binding, Signature)> {
            Outcome::Qualified((
                binding.clone(),
                Signature {
                    signer: "owner".into(),
                    reference: "r".into(),
                    complete: false,
                },
            ))
        }
    }

    #[test]
    fn a_pending_signature_is_not_evidence() {
        let binding = Binding::new(&BookId::parse("b").unwrap(), 1);
        assert!(matches!(
            evidence(&Pending, &binding, "abc"),
            Outcome::Unqualified(_)
        ));
    }
}

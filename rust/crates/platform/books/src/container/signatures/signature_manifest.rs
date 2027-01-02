//! The signatures a container records: each over the manifest digest it was made for. A signature over another digest
//! is kept as history and does not count for this container.

use super::signer_reference::SignerReference;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signature {
    pub signer: SignerReference,
    pub manifest_sha256: String,
    pub reference: String,
}

pub fn for_container<'a>(signatures: &'a [Signature], manifest_sha256: &str) -> Vec<&'a Signature> {
    signatures
        .iter()
        .filter(|signature| signature.manifest_sha256 == manifest_sha256)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_signature_over_another_manifest_does_not_count() {
        let signer = SignerReference {
            signer: "s".into(),
            key_edition: 1,
        };
        let sigs = [
            Signature {
                signer: signer.clone(),
                manifest_sha256: "a".into(),
                reference: "r1".into(),
            },
            Signature {
                signer,
                manifest_sha256: "b".into(),
                reference: "r2".into(),
            },
        ];
        assert_eq!(for_container(&sigs, "a").len(), 1);
    }
}

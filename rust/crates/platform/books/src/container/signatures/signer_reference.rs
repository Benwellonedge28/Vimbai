//! Who signed, as a reference the identity owner holds, at the edition they signed with.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignerReference {
    pub signer: String,
    pub key_edition: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_signer_is_a_reference_and_an_edition() {
        let signer = SignerReference {
            signer: "identity:rudo".into(),
            key_edition: 2,
        };
        assert_eq!(signer.key_edition, 2);
    }
}

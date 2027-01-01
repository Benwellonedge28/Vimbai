//! A signature check's result, as Security reports it, for one edition of one record in one Book. A valid signature says who signed
//! those bytes; it says nothing about whether the entries were posted or the history is complete.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignatureResult {
    pub verifier_result: String,
    pub book: String,
    pub record: String,
    pub edition: u32,
    pub valid: bool,
}

/// What a valid signature supports, and no more.
pub fn supports(result: &SignatureResult, book: &str, record: &str, edition: u32) -> bool {
    result.valid && result.book == book && result.record == record && result.edition == edition
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_valid_signature_over_another_edition_supports_nothing_here() {
        let signed = SignatureResult {
            verifier_result: "vr-1".into(),
            book: "b".into(),
            record: "checkpoint-40".into(),
            edition: 1,
            valid: true,
        };
        assert!(supports(&signed, "b", "checkpoint-40", 1));
        assert!(!supports(&signed, "b", "checkpoint-40", 2));
        assert!(!supports(
            &SignatureResult {
                valid: false,
                ..signed
            },
            "b",
            "checkpoint-40",
            1
        ));
    }
}

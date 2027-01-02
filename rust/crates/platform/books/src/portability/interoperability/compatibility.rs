//! What an interoperability check may claim: that a given reader handled given content in full, for one format profile.
//! It is never a claim about a brand or a whole product.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Evidence {
    pub reader: String,
    pub reader_version: String,
    pub content_sha256: String,
    pub complete: bool,
}

pub fn claim(evidence: &Evidence) -> Option<String> {
    evidence.complete.then(|| {
        format!(
            "{} {} read content {} in full.",
            evidence.reader,
            evidence.reader_version,
            &evidence.content_sha256[..12.min(evidence.content_sha256.len())]
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_partial_read_makes_no_claim() {
        let evidence = Evidence {
            reader: "Sheets".into(),
            reader_version: "2027.1".into(),
            content_sha256: "abcdef0123456789".into(),
            complete: false,
        };
        assert!(claim(&evidence).is_none());
        assert!(claim(&Evidence {
            complete: true,
            ..evidence
        })
        .unwrap()
        .contains("2027.1"));
    }
}

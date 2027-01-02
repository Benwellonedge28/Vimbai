//! Full disclosure: required disclosures and the limits of the evidence go to the report cut they belong to. A
//! controlled reference is passed in place of protected source content whenever it is enough.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Content {
    Reference(String),
    Protected(String),
}

pub struct Disclosure {
    pub requirement: String,
    pub cut: String,
    pub content: Content,
}

/// Replace protected content with its reference when a reference suffices.
pub fn prepare(
    requirement: &str,
    cut: &str,
    reference: &str,
    protected: Option<&str>,
    reference_suffices: bool,
) -> Disclosure {
    let content = match protected {
        Some(text) if !reference_suffices => Content::Protected(text.to_owned()),
        _ => Content::Reference(reference.to_owned()),
    };
    Disclosure {
        requirement: requirement.into(),
        cut: cut.into(),
        content,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reference_is_used_when_it_is_enough() {
        assert_eq!(
            prepare(
                "related parties",
                "2027-01",
                "doc-7",
                Some("salary detail"),
                true
            )
            .content,
            Content::Reference("doc-7".into())
        );
        assert_eq!(
            prepare("related parties", "2027-01", "doc-7", Some("terms"), false).content,
            Content::Protected("terms".into())
        );
    }
}

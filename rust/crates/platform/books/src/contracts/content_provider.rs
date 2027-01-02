//! Content a Book refers to, fetched by its exact reference and checked against its own bytes. Two documents with the
//! same name, size or date are not the same document.

use super::Outcome;

/// An exact reference to content: its id and the digest of the bytes it was recorded with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContentRef {
    pub id: String,
    pub sha256: String,
}

pub trait ContentProvider {
    fn fetch(&self, reference: &ContentRef) -> Outcome<Vec<u8>>;
}

/// The bytes, only when they are the bytes the reference was recorded with.
pub fn verified<P: ContentProvider + ?Sized>(
    provider: &P,
    reference: &ContentRef,
) -> Outcome<Vec<u8>> {
    match provider.fetch(reference) {
        Outcome::Qualified(bytes)
            if vimbai_common::hash::sha256_hex(&bytes) == reference.sha256 =>
        {
            Outcome::Qualified(bytes)
        }
        Outcome::Qualified(_) => Outcome::Unqualified(format!(
            "The content returned for {} is not the content recorded.",
            reference.id
        )),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Returns(Vec<u8>);
    impl ContentProvider for Returns {
        fn fetch(&self, _: &ContentRef) -> Outcome<Vec<u8>> {
            Outcome::Qualified(self.0.clone())
        }
    }

    #[test]
    fn different_bytes_under_the_same_id_do_not_qualify() {
        let reference = ContentRef {
            id: "receipt".into(),
            sha256: vimbai_common::hash::sha256_hex(b"paid 10"),
        };
        assert!(verified(&Returns(b"paid 10".to_vec()), &reference).is_qualified());
        assert!(!verified(&Returns(b"paid 90".to_vec()), &reference).is_qualified());
    }
}

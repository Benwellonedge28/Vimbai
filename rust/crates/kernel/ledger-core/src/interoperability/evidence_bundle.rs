//! A bundle of evidence sent between systems. Each item says what kind it is, who issued it, for which Book and edition. An item of a kind
//! the reader does not support is set aside, never read as if it were a supported kind.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvidenceItem {
    pub kind: String,
    pub issuer: String,
    pub book: String,
    pub edition: u32,
}

pub fn usable<'a>(
    bundle: &'a [EvidenceItem],
    supported: &[&str],
    book: &str,
) -> (Vec<&'a EvidenceItem>, Vec<&'a EvidenceItem>) {
    bundle
        .iter()
        .partition(|one| supported.contains(&one.kind.as_str()) && one.book == book)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unsupported_kind_or_another_books_evidence_is_set_aside() {
        let item = |kind: &str, book: &str| EvidenceItem {
            kind: kind.into(),
            issuer: "x".into(),
            book: book.into(),
            edition: 1,
        };
        let bundle = [
            item("chain-walk", "b"),
            item("zk-proof", "b"),
            item("chain-walk", "c"),
        ];
        let (kept, set_aside) = usable(&bundle, &["chain-walk"], "b");
        assert_eq!(kept.len(), 1);
        assert_eq!(set_aside.len(), 2);
    }
}

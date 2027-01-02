//! Compliance evidence is bound to a requirement id, its edition, the responsible source, the Book and the cut, and must
//! resolve to something real. A copied status label is not evidence.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Evidence {
    pub requirement: String,
    pub edition: String,
    pub source: String,
    pub book: String,
    pub cut: String,
    pub link: Option<String>,
}

pub fn accept(
    evidence: &Evidence,
    requirement: &str,
    edition: &str,
    book: &str,
    resolves: impl Fn(&str) -> bool,
) -> Result<(), String> {
    if evidence.requirement != requirement || evidence.edition != edition {
        return Err("The evidence is for another requirement or edition.".into());
    }
    if evidence.book != book {
        return Err(format!(
            "The evidence belongs to {}, not {book}.",
            evidence.book
        ));
    }
    match &evidence.link {
        Some(link) if resolves(link) => Ok(()),
        Some(link) => Err(format!("{link} does not resolve.")),
        None => Err("A status label is not evidence; a link is needed.".into()),
    }
}

#[cfg(test)]
pub(crate) fn evidence(requirement: &str, book: &str) -> Evidence {
    Evidence {
        requirement: requirement.into(),
        edition: "2026".into(),
        source: "finance".into(),
        book: book.into(),
        cut: "2027-01-31".into(),
        link: Some(format!("doc-{requirement}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evidence_from_another_book_or_without_a_link_is_refused() {
        let resolves = |_: &str| true;
        assert!(accept(&evidence("r1", "book-b"), "r1", "2026", "book-b", resolves).is_ok());
        assert!(accept(&evidence("r1", "book-c"), "r1", "2026", "book-b", resolves).is_err());
        assert!(accept(
            &Evidence {
                link: None,
                ..evidence("r1", "book-b")
            },
            "r1",
            "2026",
            "book-b",
            resolves
        )
        .is_err());
    }
}

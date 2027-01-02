//! A copied segment is named by its ledger, its Book and the span of places it covers. The same span in another Book is another segment.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SegmentId {
    pub ledger: String,
    pub book: String,
    pub from: u64,
    pub through: u64,
}

impl SegmentId {
    pub fn well_formed(&self) -> bool {
        self.from >= 1 && self.through >= self.from
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_span_in_two_books_is_two_segments() {
        let at = |book: &str| SegmentId {
            ledger: "l".into(),
            book: book.into(),
            from: 1,
            through: 40,
        };
        assert_ne!(at("b1"), at("b2"));
        assert!(at("b1").well_formed());
        assert!(!SegmentId {
            from: 5,
            through: 4,
            ..at("b1")
        }
        .well_formed());
    }
}

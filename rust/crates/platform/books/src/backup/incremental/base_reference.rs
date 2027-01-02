//! The base an incremental backup builds on: its Book, generation and cut. A base from another generation of the same
//! Book id does not qualify, so old rights are not revived behind the same id.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Base {
    pub book: String,
    pub generation: u64,
    pub through_sequence: i64,
}

pub fn qualifies(base: &Base, book: &str, generation: u64) -> bool {
    base.book == book && base.generation == generation
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_base_from_an_older_generation_does_not_qualify() {
        let base = Base {
            book: "b".into(),
            generation: 2,
            through_sequence: 40,
        };
        assert!(qualifies(&base, "b", 2));
        assert!(!qualifies(&base, "b", 3));
    }
}

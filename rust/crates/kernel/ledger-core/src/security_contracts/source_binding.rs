//! An effect is tied to the source that asked for it: its Book, the source record and its exact edition. A source with a similar name is
//! not the source.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceBinding {
    pub book: String,
    pub source: String,
    pub edition: u32,
}

pub fn same_source(bound: &SourceBinding, asserted: &SourceBinding) -> bool {
    bound == asserted
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_later_edition_of_the_source_is_not_the_bound_source() {
        let bound = SourceBinding {
            book: "b".into(),
            source: "inv-9".into(),
            edition: 2,
        };
        assert!(same_source(&bound, &bound.clone()));
        assert!(!same_source(
            &bound,
            &SourceBinding {
                edition: 3,
                ..bound.clone()
            }
        ));
        assert!(!same_source(
            &bound,
            &SourceBinding {
                source: "inv-9 ".into(),
                ..bound.clone()
            }
        ));
    }
}

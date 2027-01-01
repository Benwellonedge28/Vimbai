//! Why a correction was made: a reason from the owner's register, at the edition it was approved, with any free text beside it. Two
//! corrections with the same words but different reasons stay different.

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Reason {
    pub code: String,
    pub edition: u32,
    pub words: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_words_under_two_reasons_are_two_reasons() {
        let one = Reason {
            code: "price-error".into(),
            edition: 1,
            words: "Adjustment".into(),
        };
        let other = Reason {
            code: "duplicate-invoice".into(),
            edition: 1,
            words: "Adjustment".into(),
        };
        assert_ne!(one, other);
        let both = std::collections::BTreeSet::from([one.clone(), other.clone()]);
        assert_eq!(both.len(), 2);
    }
}

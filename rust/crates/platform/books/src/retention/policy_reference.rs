//! The retention policy a Book follows, by reference: which policy, which edition, how many years.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetentionReference {
    pub policy: String,
    pub edition: u32,
    pub years: i32,
    pub applied: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reference_carries_its_edition() {
        let reference = RetentionReference {
            policy: "tax-records".into(),
            edition: 2,
            years: 7,
            applied: true,
        };
        assert_eq!(reference.edition, 2);
    }
}

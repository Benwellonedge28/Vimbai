//! The jurisdiction a Book is kept under, as its owner set it at an edition. Books reads it; it never infers a country
//! from a phone number, a currency or the language of the screen.

use super::{Category, PolicyRecord};
use crate::contracts::Binding;

/// The jurisdiction in effect: only from an applied, verified jurisdiction record.
pub fn in_effect<'a>(records: &'a [PolicyRecord], asked: &Binding) -> Option<&'a str> {
    records
        .iter()
        .filter(|record| record.category == Category::Jurisdiction && record.in_effect(asked))
        .max_by_key(|record| record.edition)
        .map(|record| record.policy.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contracts::Stage;
    use crate::policies::record;

    #[test]
    fn only_an_applied_verified_jurisdiction_counts() {
        let mut planned = record(Category::Jurisdiction, Stage::Planned, true);
        planned.policy = "ZA".into();
        let mut applied = record(Category::Jurisdiction, Stage::Applied, true);
        applied.policy = "FR".into();
        assert_eq!(in_effect(&[planned.clone()], &planned.binding), None);
        assert_eq!(
            in_effect(&[planned, applied.clone()], &applied.binding),
            Some("FR")
        );
    }
}

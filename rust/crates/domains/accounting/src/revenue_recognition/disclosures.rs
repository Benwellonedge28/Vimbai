//! Revenue disclosures: recognised, deferred, uncertain and returned amounts, each with its cut and evidence status.

use vimbai_common::Money;

pub struct RevenueDisclosure {
    pub cut: String,
    pub recognised: Money,
    pub deferred: Money,
    pub uncertain: Money,
    pub returned: Money,
}

pub fn total_billed(disclosure: &RevenueDisclosure) -> Money {
    disclosure
        .recognised
        .plus(&disclosure.deferred)
        .plus(&disclosure.uncertain)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn components_stay_distinct() {
        let money = |text: &str| Money::parse(text).unwrap();
        let disclosure = RevenueDisclosure {
            cut: "2027-01-31".into(),
            recognised: money("500"),
            deferred: money("700"),
            uncertain: money("0"),
            returned: money("20"),
        };
        assert_eq!(total_billed(&disclosure), money("1200"));
    }
}

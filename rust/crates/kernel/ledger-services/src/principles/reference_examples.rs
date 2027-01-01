//! Worked examples, marked as examples. Their amounts are exact as written; a screen may round them for display, and the example keeps
//! the exact figure beside the rounded one.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Example {
    pub title: &'static str,
    pub debit: &'static str,
    pub credit: &'static str,
    pub amount: Money,
    /// Always true: an example is never a posting.
    pub illustrative: bool,
}

impl Example {
    pub fn shown(&self, places: u32) -> (String, String) {
        (
            self.amount.to_fixed(places.into()),
            self.amount.to_every_place(),
        )
    }
}

pub fn examples() -> Vec<Example> {
    vec![
        Example {
            title: "A sale on credit",
            debit: "Accounts Receivable",
            credit: "Sales",
            amount: Money::parse("1250.005").expect("an amount written here"),
            illustrative: true,
        },
        Example {
            title: "Rent paid from the bank",
            debit: "Rent",
            credit: "Bank",
            amount: Money::parse("800").expect("an amount written here"),
            illustrative: true,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_example_keeps_its_exact_figure_beside_the_rounded_one() {
        let sale = &examples()[0];
        let (rounded, exact) = sale.shown(2);
        assert_ne!(rounded, exact);
        assert!(sale.illustrative);
    }
}

//! Presenting translated amounts: each carries its coverage and rate lineage, and a translation of an incomplete cut is
//! never called a final statement. A later edition never changes an earlier one.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Translated {
    pub edition: String,
    pub amount: Money,
    pub rate_lineage: String,
    pub final_statement: bool,
}

pub fn present(
    edition: &str,
    amount: Money,
    rate_lineage: &str,
    coverage_complete: bool,
) -> Translated {
    Translated {
        edition: edition.into(),
        amount,
        rate_lineage: rate_lineage.into(),
        final_statement: coverage_complete,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_incomplete_cut_is_not_final_and_editions_stay_apart() {
        let t1 = present(
            "T1",
            Money::parse("110").unwrap(),
            "EUR/USD 1.10 rev 1",
            false,
        );
        let t2 = present(
            "T2",
            Money::parse("120").unwrap(),
            "EUR/USD 1.20 rev 1",
            true,
        );
        assert!(!t1.final_statement);
        assert_eq!(t1.amount, Money::parse("110").unwrap());
        assert_ne!(t1, t2);
    }
}

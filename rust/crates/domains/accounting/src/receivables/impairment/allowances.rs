//! Allowances: the gross receivable and the allowance are carried separately, with the exact basis and the journal that
//! recognised it. Gross USD 100 and an allowance of 15 with no write-off stay two figures.

use vimbai_common::Money;

pub struct Carried {
    pub gross: Money,
    pub allowance: Money,
    pub basis: String,
    pub journal: Option<String>,
}

impl Carried {
    pub fn net(&self) -> Money {
        self.gross.minus(&self.allowance)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gross_and_allowance_stay_apart() {
        let money = |text: &str| Money::parse(text).unwrap();
        let carried = Carried {
            gross: money("100"),
            allowance: money("15"),
            basis: "ecl matrix v2".into(),
            journal: Some("je-40".into()),
        };
        assert_eq!(
            (carried.gross.clone(), carried.net()),
            (money("100"), money("85"))
        );
    }
}

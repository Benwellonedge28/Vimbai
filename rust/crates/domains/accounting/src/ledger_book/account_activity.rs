//! Account activity: exact typed movements for one account, at one cut, each with its effect identity. Partial coverage is
//! stated.

use vimbai_common::Money;

pub struct Movement {
    pub effect: String,
    pub account: String,
    pub recorded_at: String,
    pub amount: Money,
}

pub fn activity<'a>(
    movements: &'a [Movement],
    account: &str,
    cut: &str,
    covered_through: &str,
) -> (Vec<&'a Movement>, bool) {
    let rows = movements
        .iter()
        .filter(|movement| movement.account == account && movement.recorded_at.as_str() <= cut)
        .collect();
    (rows, covered_through >= cut)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_coverage_is_stated() {
        let movements = vec![Movement {
            effect: "e1".into(),
            account: "bank".into(),
            recorded_at: "2027-01-10".into(),
            amount: Money::parse("5").unwrap(),
        }];
        let (rows, complete) = activity(&movements, "bank", "2027-01-31", "2027-01-20");
        assert_eq!(rows.len(), 1);
        assert!(!complete);
    }
}

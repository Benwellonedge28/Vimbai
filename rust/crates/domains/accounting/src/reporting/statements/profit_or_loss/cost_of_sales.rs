//! Cost of sales: exact costs tied to qualified stock issues that match the revenue recognised. A cost that is not
//! available stays unknown.

use vimbai_common::Money;

use super::super::super::Figure;

pub fn cost_of_sales(issues: &[Option<Money>]) -> Figure {
    let mut known = Money::zero();
    let mut missing = Vec::new();
    for (index, issue) in issues.iter().enumerate() {
        match issue {
            Some(cost) => known = known.plus(cost),
            None => missing.push(format!("cost of issue {index}")),
        }
    }
    if missing.is_empty() {
        Figure::Qualified(known)
    } else {
        Figure::Incomplete { known, missing }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unavailable_cost_stays_unknown() {
        assert_eq!(
            cost_of_sales(&[Some(Money::parse("30").unwrap())]),
            Figure::money("30")
        );
        assert!(cost_of_sales(&[Some(Money::parse("30").unwrap()), None])
            .qualified()
            .is_none());
    }
}

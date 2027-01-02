//! Budget against actual: compared from nominated cuts, with any difference of basis disclosed. Neither position
//! overwrites the other, and when the period definitions do not match the comparison is incomplete rather than a
//! variance.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub enum Comparison {
    Variance {
        budget: Money,
        actual: Money,
        variance: Money,
    },
    Incomplete(String),
}

pub fn compare(
    budget: &Money,
    budget_period: &str,
    actual: &Money,
    actual_period: &str,
) -> Comparison {
    if budget_period != actual_period {
        return Comparison::Incomplete(format!(
            "The budget covers {budget_period} and the actual {actual_period}."
        ));
    }
    Comparison::Variance {
        budget: budget.clone(),
        actual: actual.clone(),
        variance: actual.minus(budget),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mismatched_periods_give_no_variance() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert!(matches!(
            compare(&money("50"), "FY2027", &money("40"), "FY2027-H1"),
            Comparison::Incomplete(_)
        ));
        assert_eq!(
            compare(&money("50"), "FY2027", &money("40"), "FY2027"),
            Comparison::Variance {
                budget: money("50"),
                actual: money("40"),
                variance: money("-10")
            }
        );
    }
}

//! Recognising an accrued expense: for a service consumed with a supported estimate and no bill, debit the expense and
//! credit the accrued liability in the service period.

use vimbai_common::Money;

pub fn lines(
    estimate: &Money,
    service_period: &str,
    bill_exists: bool,
) -> Result<[(String, Money, Money); 2], String> {
    if bill_exists {
        return Err("A bill already exists; post the bill instead.".into());
    }
    Ok([
        (
            format!("expense {service_period}"),
            estimate.clone(),
            Money::zero(),
        ),
        (
            format!("accrued liability {service_period}"),
            Money::zero(),
            estimate.clone(),
        ),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_estimate_is_charged_and_owed() {
        let estimate = Money::parse("100").unwrap();
        let [expense, liability] = lines(&estimate, "2026-11", false).unwrap();
        assert_eq!(
            (expense.1, liability.2),
            (estimate.clone(), estimate.clone())
        );
        assert!(lines(&estimate, "2026-11", true).is_err());
    }
}

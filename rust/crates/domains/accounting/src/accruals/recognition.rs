//! Choosing how an accrual is recognised: the family (accrued expense, accrued income, prepayment, deferred income) and the
//! period it belongs to come from approved evidence and policy. The cash date alone never decides the period.

#[derive(Debug, PartialEq, Eq)]
pub enum Family {
    AccruedExpense,
    AccruedIncome,
    Prepayment,
    DeferredIncome,
}

pub fn family(
    is_cost: bool,
    performed_before_billing: bool,
    cash_before_performance: bool,
) -> Option<Family> {
    match (is_cost, performed_before_billing, cash_before_performance) {
        (true, true, false) => Some(Family::AccruedExpense),
        (false, true, false) => Some(Family::AccruedIncome),
        (true, false, true) => Some(Family::Prepayment),
        (false, false, true) => Some(Family::DeferredIncome),
        _ => None,
    }
}

pub fn period(service_period: Option<&str>, _cash_date: &str) -> Option<String> {
    service_period.map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_service_period_decides_not_the_cash_date() {
        assert_eq!(family(true, true, false), Some(Family::AccruedExpense));
        assert_eq!(family(false, false, true), Some(Family::DeferredIncome));
        assert_eq!(
            period(Some("2026-11"), "2026-12-05").as_deref(),
            Some("2026-11")
        );
        assert_eq!(period(None, "2026-12-05"), None);
    }
}

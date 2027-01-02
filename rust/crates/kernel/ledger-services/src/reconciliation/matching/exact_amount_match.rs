//! Partners by amount in the same currency on the same day, within the currency's tolerance. Equal amounts make a row eligible; they
//! do not make it the partner when another row is eligible too.

use crate::reconciliation::matching::candidate::Row;
use crate::reconciliation::matching::date_constraints::same_day;
use crate::reconciliation::tolerance_policy::TolerancePolicy;

pub fn candidates<'a>(row: &Row, open: &[&'a Row], policy: &TolerancePolicy) -> Vec<&'a Row> {
    open.iter()
        .copied()
        .filter(|other| {
            other.currency == row.currency
                && same_day(row, other)
                && policy.close_enough(&row.currency, &row.amount, &other.amount)
        })
        .collect()
}

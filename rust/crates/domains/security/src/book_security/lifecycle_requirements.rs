//! Disclose a protected Book's accounting period lifecycle without private annotations.

use std::collections::BTreeSet;

use serde_json::Value;
use vimbai_common::dates::month_of;
use vimbai_store::{
    protected_reporting::{ReportRead, CLOSED_PERIODS},
    read::field,
    Graph, StoreError, CLOSED_PERIOD,
};

use crate::{
    context::builder::SecurityContext, enforcement::field_disclosure, evaluation::EvaluationBudget,
    ledger_security::historical_access::is_business_date, policies::registry::StoredAuthority,
};

pub fn closed_period_rows(
    graph: &(impl Graph + ?Sized),
    context: &SecurityContext,
    authority: &StoredAuthority,
    read: ReportRead<'_>,
    budget: EvaluationBudget,
) -> Result<Vec<Value>, StoreError> {
    if read.operation != CLOSED_PERIODS
        || !read
            .parameters
            .as_object()
            .is_some_and(|fields| fields.is_empty())
    {
        return Err(vimbai_store::read::refused(
            "closed periods require an empty selector",
        ));
    }
    let rows =
        super::reporting_disclosure::read_report_rows(graph, context, authority, read, budget)?;
    project(rows)
}

fn project(rows: Vec<(String, Value)>) -> Result<Vec<Value>, StoreError> {
    let mut active = BTreeSet::new();
    let invalid = || StoreError::Conflict("invalid protected accounting period lifecycle".into());
    let mut records = Vec::with_capacity(rows.len());
    for (kind, row) in rows {
        let period = field(&row, "period");
        let closes = field(&row, "closes_on");
        let reopened = field(&row, "reopened_on");
        if kind != CLOSED_PERIOD.label
            || !is_business_date(closes)
            || month_of(&format!("{period}-01")).as_deref() != Some(period)
            || month_of(closes)
                .as_deref()
                .is_some_and(|month| month < period)
            || row
                .get("reopened_on")
                .is_some_and(|value| !value.is_null() && !value.is_string())
            || (!reopened.is_empty() && (!is_business_date(reopened) || reopened < closes))
            || (reopened.is_empty() && !active.insert(period.to_owned()))
        {
            return Err(invalid());
        }
        records.push(Value::Object(field_disclosure::fields(
            &row,
            &["period", "closes_on", "reopened_on"],
        )?));
    }
    records.sort_by(|one, two| {
        field(two, "period")
            .cmp(field(one, "period"))
            .then(field(two, "closes_on").cmp(field(one, "closes_on")))
            .then(field(two, "reopened_on").cmp(field(one, "reopened_on")))
    });
    Ok(records)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn rejects_duplicate_active_closes_and_omits_the_actor() {
        let row = json!({"period": "2026-12", "closes_on": "2026-12-05", "closed_by": "private"});
        let kind = CLOSED_PERIOD.label.to_owned();
        let projected = project(vec![(kind.clone(), row.clone())]).unwrap();
        assert!(projected[0].get("closed_by").is_none());
        assert!(project(vec![(kind.clone(), row.clone()), (kind, row)]).is_err());
    }
}

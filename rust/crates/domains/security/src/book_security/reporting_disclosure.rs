//! Admit and load one complete Book-scoped input for an accounting report.

use std::{
    collections::{BTreeMap, BTreeSet},
    num::NonZeroUsize,
};

use serde_json::Value;
use vimbai_store::{
    protected_reporting::{ReportRead, CASH_FLOW},
    read::{field, refused},
    BookScope, Graph, StoreError, CASH_BANK_ACCOUNT, JOURNAL_ENTRY, JOURNAL_LINE, LEDGER_ACCOUNT,
};

use crate::{
    context::{action::Action, builder::SecurityContext},
    evaluation::{EvaluationBudget, ProtectedRequest},
    foundation::validation::identifier,
    ledger_security::{historical_access, verification},
    monetary_security::precision::input_validation::{check_journal_amounts, check_stored_amount},
    policies::registry::StoredAuthority,
    resource_security::computational_requirements::require_report_work,
};

use super::{access_requirements, isolation_verification, policy_scope::report_resource};

pub struct ReportInputs {
    accounts: Vec<Value>,
    journals: Vec<Value>,
    cash_accounts: Vec<Value>,
}

impl ReportInputs {
    pub fn accounts(&self) -> &[Value] {
        &self.accounts
    }
    pub fn journals(&self) -> &[Value] {
        &self.journals
    }
    pub fn cash_accounts(&self) -> &[Value] {
        &self.cash_accounts
    }
}

pub fn load(
    graph: &(impl Graph + ?Sized),
    context: &SecurityContext,
    authority: &StoredAuthority,
    read: ReportRead<'_>,
    evaluation_budget: EvaluationBudget,
    work_limit: NonZeroUsize,
) -> Result<ReportInputs, StoreError> {
    let rows = read_report_rows(graph, context, authority, read, evaluation_budget)?;
    assemble(
        context.scope(),
        rows,
        work_limit,
        evaluation_budget.decimal_digits,
        read.operation == CASH_FLOW,
    )
}

pub(crate) fn read_report_rows(
    graph: &(impl Graph + ?Sized),
    context: &SecurityContext,
    authority: &StoredAuthority,
    read: ReportRead<'_>,
    evaluation_budget: EvaluationBudget,
) -> Result<Vec<(String, Value)>, StoreError> {
    historical_access::require_dates(read.parameters)?;
    let fields = read
        .parameters
        .as_object()
        .ok_or_else(|| refused("invalid report parameters"))?;
    for key in ["account_number", "bank_account", "after_id"] {
        if let Some(number) = fields.get(key) {
            identifier(
                number
                    .as_str()
                    .ok_or_else(|| refused("invalid report account"))?,
            )
            .map_err(|error| refused(error.code()))?;
        }
    }
    let resource = report_resource(context, read.operation, read.parameters)?;
    let action = Action::new(read.operation.to_owned()).map_err(|error| refused(error.code()))?;
    let decimals = BTreeSet::new();
    let command = read.canonical();
    let request =
        ProtectedRequest::from_executor("report", &resource, &action, &command, fields, &decimals)
            .map_err(|error| refused(error.code()))?;
    let guard = access_requirements::authorise(context, authority, &request, evaluation_budget)?;
    let rows = graph.store_protected_report(context.scope(), read, &guard)?;
    isolation_verification::require_snapshot(context.scope(), read, &rows)?;
    Ok(rows)
}

pub(crate) fn prepare_reconciliation_inputs(
    scope: &BookScope,
    rows: Vec<(String, Value)>,
    work_limit: NonZeroUsize,
    digits: NonZeroUsize,
) -> Result<ReportInputs, StoreError> {
    crate::verification::isolation_verification::require_unique_rows(scope, &rows)?;
    assemble(scope, rows, work_limit, digits, false)
}

fn assemble(
    scope: &BookScope,
    rows: Vec<(String, Value)>,
    work_limit: NonZeroUsize,
    digits: NonZeroUsize,
    includes_cash: bool,
) -> Result<ReportInputs, StoreError> {
    let mut accounts = BTreeMap::new();
    let mut journals = BTreeMap::new();
    let mut lines = Vec::new();
    let mut cash_accounts = BTreeMap::new();
    for (kind, record) in rows {
        if field(&record, "book_id") != scope.book_id {
            return Err(corrupt());
        }
        if kind == LEDGER_ACCOUNT.label {
            let number = field(&record, "account_number").to_owned();
            if identifier(&number).is_err() || accounts.insert(number, record).is_some() {
                return Err(corrupt());
            }
        } else if kind == JOURNAL_ENTRY.label {
            let id = field(&record, "id").to_owned();
            if record
                .get("lines")
                .is_some_and(|embedded| embedded.as_array().is_none_or(|lines| !lines.is_empty()))
                || journals.insert(id, (record, Vec::new())).is_some()
            {
                return Err(corrupt());
            }
        } else if kind == JOURNAL_LINE.label {
            lines.push(record);
        } else if includes_cash && kind == CASH_BANK_ACCOUNT.label {
            match record.get("is_active").and_then(Value::as_bool) {
                Some(false) => continue,
                Some(true) => {}
                None => return Err(corrupt()),
            }
            let code = field(&record, "account_code").to_owned();
            check_stored_amount(&record["current_balance"], digits).map_err(|_| corrupt())?;
            if identifier(&code).is_err() || cash_accounts.insert(code, record).is_some() {
                return Err(corrupt());
            }
        } else {
            return Err(corrupt());
        }
    }
    let records = journals
        .len()
        .checked_add(lines.len())
        .ok_or_else(corrupt)?;
    if cash_accounts
        .keys()
        .any(|code| !accounts.contains_key(code))
    {
        return Err(corrupt());
    }
    let lookups = accounts
        .len()
        .checked_add(cash_accounts.len())
        .ok_or_else(corrupt)?;
    require_report_work(lookups, records, work_limit)?;
    for line in lines {
        let (_, children) = journals
            .get_mut(field(&line, "entry_id"))
            .ok_or_else(corrupt)?;
        children.push(line);
    }
    let journals = journals
        .into_values()
        .filter(|(entry, _)| field(entry, "status") == "posted")
        .map(|(mut entry, mut children)| {
            children.sort_by_key(|line| line["line_no"].as_u64());
            verification::require_journal_lines(scope, field(&entry, "id"), &children)?;
            if vimbai_common::dates::day_of(field(&entry, "entry_date")).is_none()
                || children
                    .iter()
                    .any(|line| !accounts.contains_key(field(line, "account_number")))
            {
                return Err(corrupt());
            }
            entry["lines"] = Value::Array(children);
            check_journal_amounts(&entry, digits).map_err(|_| corrupt())?;
            Ok(entry)
        })
        .collect::<Result<Vec<_>, StoreError>>()?;
    Ok(ReportInputs {
        accounts: accounts.into_values().collect(),
        journals,
        cash_accounts: cash_accounts.into_values().collect(),
    })
}

fn corrupt() -> StoreError {
    StoreError::Conflict("report snapshot contains inconsistent ledger records".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn rejects_a_foreign_row_and_an_incomplete_posted_journal() {
        let scope = BookScope::new("actor", "book");
        let budget = NonZeroUsize::new(10).unwrap();
        let foreign = json!({"id": "a", "book_id": "other", "account_number": "1010"});
        assert!(assemble(
            &scope,
            vec![(LEDGER_ACCOUNT.label.to_owned(), foreign)],
            budget,
            budget,
            false
        )
        .is_err());
        let posted =
            json!({"id": "j", "book_id": "book", "status": "posted", "entry_date": "2026-12-02"});
        assert!(assemble(
            &scope,
            vec![(JOURNAL_ENTRY.label.to_owned(), posted)],
            budget,
            budget,
            false
        )
        .is_err());
    }

    #[test]
    fn rejects_work_beyond_the_budget() {
        let scope = BookScope::new("actor", "book");
        let limit = NonZeroUsize::new(1).unwrap();
        let one = json!({"id": "a", "book_id": "book", "account_number": "1010"});
        let two = json!({"id": "b", "book_id": "book", "account_number": "1020"});
        let accounts = vec![
            (LEDGER_ACCOUNT.label.to_owned(), one),
            (LEDGER_ACCOUNT.label.to_owned(), two),
        ];
        assert!(assemble(&scope, accounts, limit, limit, false).is_err());
    }
}

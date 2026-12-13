//! Validate ledger records and reconstruct their accounting relationships for recovery.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;
use vimbai_store::{
    dump::{Dump, Edge},
    read::{field, journal_amount},
    BookScope, StoreError, JOURNAL_ENTRY, JOURNAL_LINE, LEDGER_ACCOUNT,
};

use crate::{
    foundation::validation::identifier,
    key_policy::security_domains::KeyDomain,
    monetary_security::precision::input_validation::check_journal_amounts,
    verification::{
        historical_verification::assemble, isolation_verification::require_unique_rows,
    },
};

use super::backup_requirements::RecoveryLimits;

fn invalid() -> StoreError {
    StoreError::Conflict(
        "ledger recovery dump contains inconsistent records or relationships".into(),
    )
}

pub(crate) fn ledger_dump(
    source: Dump,
    domain: &KeyDomain,
    limits: &RecoveryLimits,
    strict: bool,
) -> Result<(Dump, Vec<Value>), StoreError> {
    let scope = BookScope::new("ledger-recovery", domain.book_id());
    let selected = |kind: &str| {
        [
            LEDGER_ACCOUNT.label,
            JOURNAL_ENTRY.label,
            JOURNAL_LINE.label,
        ]
        .contains(&kind)
    };
    if strict
        && source.records.iter().any(|entry| {
            !selected(entry.kind.as_str()) || field(&entry.record, "book_id") != domain.book_id()
        })
    {
        return Err(invalid());
    }
    let mut records: Vec<_> = source
        .records
        .into_iter()
        .filter(|entry| {
            selected(entry.kind.as_str()) && field(&entry.record, "book_id") == domain.book_id()
        })
        .collect();
    if records.len() > limits.records.get() {
        return Err(vimbai_store::read::refused(
            "ledger recovery record budget exceeded",
        ));
    }
    records.sort_by(|one, two| {
        (&one.kind, field(&one.record, "id")).cmp(&(&two.kind, field(&two.record, "id")))
    });
    let mut chart = BTreeMap::new();
    let mut edges = BTreeSet::new();
    let mut row_ids = BTreeSet::new();
    for entry in &records {
        let id = field(&entry.record, "id");
        let actor = field(&entry.record, "user_id");
        if identifier(id).is_err() || identifier(actor).is_err() || !row_ids.insert(id) {
            return Err(invalid());
        }
        let label = match entry.kind.as_str() {
            kind if kind == LEDGER_ACCOUNT.label => {
                let number = field(&entry.record, "account_number");
                if identifier(number).is_err() || chart.insert(number, id).is_some() {
                    return Err(invalid());
                }
                LEDGER_ACCOUNT.edge
            }
            kind if kind == JOURNAL_ENTRY.label => JOURNAL_ENTRY.edge,
            _ => continue,
        };
        edges.insert((actor.to_owned(), label.to_owned(), id.to_owned()));
    }
    let mut journal_rows = Vec::new();
    for entry in &records {
        if entry.kind == JOURNAL_LINE.label {
            let line = &entry.record;
            let side = field(line, "side");
            let id = field(line, "id");
            let parent = field(line, "entry_id");
            let account = chart
                .get(field(line, "account_number"))
                .ok_or_else(invalid)?;
            let label = match side {
                "debit" => "DEBITED",
                "credit" => "CREDITED",
                _ => return Err(invalid()),
            };
            edges.insert((
                parent.to_owned(),
                JOURNAL_LINE.edge.to_owned(),
                id.to_owned(),
            ));
            edges.insert((id.to_owned(), label.to_owned(), (*account).to_owned()));
        }
        if entry.kind != LEDGER_ACCOUNT.label {
            journal_rows.push((entry.kind.clone(), entry.record.clone()));
        }
    }
    require_unique_rows(&scope, &journal_rows)?;
    let journal = assemble(&scope, journal_rows)?;
    for entry in &journal {
        check_journal_amounts(entry, limits.decimal_digits).map_err(|_| invalid())?;
        let lines = entry["lines"].as_array().ok_or_else(invalid)?;
        for line in lines {
            let debit = journal_amount(line, "debit").map_err(|_| invalid())?;
            let side = if debit.is_zero() { "credit" } else { "debit" };
            if field(line, "side") != side || field(line, "user_id") != field(entry, "user_id") {
                return Err(invalid());
            }
        }
    }
    let edges = edges
        .into_iter()
        .map(|(from, label, to)| Edge { from, label, to })
        .collect::<Vec<_>>();
    if strict && edges != source.edges {
        return Err(invalid());
    }
    Ok((Dump { records, edges }, journal))
}

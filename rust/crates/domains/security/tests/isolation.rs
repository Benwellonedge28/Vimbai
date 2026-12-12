#![forbid(unsafe_code)]

use std::num::NonZeroUsize;

use serde_json::json;
use vimbai_common::{clock::unix_microseconds, hash::sha256_hex};
use vimbai_store::{
    journal_security::JournalSecurityGuard,
    protected_reporting::{ReportBudget, ReportRead},
    sqlite::SqliteGraph,
    BookScope, Graph, Records, StoreError, LEDGER_ACCOUNT,
};

#[test]
fn native_reports_require_durable_book_admission() {
    let graph = SqliteGraph::in_memory().unwrap();
    let scope = BookScope::new("actor", "book");
    Records::new(&graph, LEDGER_ACCOUNT)
        .create(
            &scope,
            &json!({"account_number": "1000", "name": "Private Cash"}),
        )
        .unwrap();
    let parameters = json!({});
    let maximum = NonZeroUsize::new(16).unwrap();
    let read = ReportRead {
        operation: "trial-balance",
        parameters: &parameters,
        budget: ReportBudget::new(maximum, maximum),
    };
    let now = unix_microseconds().unwrap();
    let revision = sha256_hex(b"policy");
    let envelope = sha256_hex(b"envelope");
    let command = sha256_hex(&read.canonical());
    let guard = JournalSecurityGuard::from_authorised_command(
        &scope,
        &revision,
        &envelope,
        &command,
        now,
        now + 60_000_000,
        "read",
    )
    .unwrap();

    assert!(matches!(
        graph.store_protected_report(&scope, read, &guard),
        Err(StoreError::Forbidden(_))
    ));
    let other = BookScope::new("actor", "other-book");
    assert!(matches!(
        graph.store_protected_report(&other, read, &guard),
        Err(StoreError::Forbidden(_))
    ));
}

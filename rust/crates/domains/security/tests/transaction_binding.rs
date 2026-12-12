#![forbid(unsafe_code)]

use serde_json::json;
use vimbai_common::{clock::unix_microseconds, hash::sha256_hex};
use vimbai_store::{
    journal_security::JournalSecurityGuard, protected_reconciliation::canonical, BookScope,
    StoreError,
};

#[test]
fn reconciliation_decision_is_bound_to_the_book_account_date_and_amount() {
    let scope = BookScope::new("actor", "one-book");
    let command = json!({
        "bank_account": "1000", "statement_date": "2026-12-02", "statement_balance": "50.000001"
    });
    let hash = sha256_hex(&canonical(&command));
    let revision = sha256_hex(b"policy");
    let envelope = sha256_hex(b"envelope");
    let now = unix_microseconds().unwrap();
    let guard = JournalSecurityGuard::from_authorised_command(
        &scope,
        &revision,
        &envelope,
        &hash,
        now,
        now + 60_000_000,
        "create-bank-reconciliation",
    )
    .unwrap();
    assert!(guard.require_command(&scope, &canonical(&command)).is_ok());
    for (key, value) in [
        ("bank_account", "2000"),
        ("statement_date", "2026-12-03"),
        ("statement_balance", "50.000002"),
    ] {
        let mut changed = command.clone();
        changed[key] = json!(value);
        assert!(matches!(
            guard.require_command(&scope, &canonical(&changed)),
            Err(StoreError::Forbidden(_))
        ));
    }
    let foreign = BookScope::new("actor", "two-book");
    assert!(guard
        .require_command(&foreign, &canonical(&command))
        .is_err());
}

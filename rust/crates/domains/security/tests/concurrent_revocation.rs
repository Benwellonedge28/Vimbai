#![forbid(unsafe_code)]

use serde_json::json;
use vimbai_common::{
    clock::{unix_microseconds, unix_seconds},
    hash::sha256_hex,
};
use vimbai_store::{
    journal_admission::{JournalAdmissionFence, JournalRecordFence},
    journal_security::{security_authority_head_id, JournalSecurityGuard},
    shared::SharedRecords,
    sqlite::SqliteGraph,
    BookScope, Graph, PlatformRecords, RecordKind, Records, StoreError, AUTHENTICATED_SESSION,
    JOURNAL_ENTRY, JOURNAL_SECURITY_EVIDENCE, SECURITY_AUTHORITY,
};

const ACCOUNT: RecordKind = RecordKind::new("Account", "OWNS_ACCOUNT");
const BOOK: RecordKind = RecordKind::new("SyncBook", "OWNS_SYNC_BOOK");
const MEMBER: RecordKind = RecordKind::new("SyncMembership", "OWNS_SYNC_MEMBERSHIP");

#[test]
fn journal_and_receipt_recheck_admission_after_a_concurrent_change() {
    let graph = SqliteGraph::in_memory().unwrap();
    let scope = BookScope::new("actor", "book");
    let account = PlatformRecords::new(&graph, ACCOUNT)
        .create(&json!({"id": "actor", "status": "active", "session_epoch": "epoch"}))
        .unwrap();
    let sessions = PlatformRecords::new(&graph, AUTHENTICATED_SESSION);
    let session = sessions
        .create(&json!({
            "id": "session", "actor_id": "actor", "active": true, "credential_epoch": "epoch",
        }))
        .unwrap();
    let book = SharedRecords::new(&graph, BOOK)
        .create("book", &json!({"id": "book"}))
        .unwrap();
    let memberships = SharedRecords::new(&graph, MEMBER);
    let member = memberships
        .create(
            "book",
            &json!({
                "id": "membership", "member_user_id": "actor", "status": "active", "role": "owner",
            }),
        )
        .unwrap();
    let admission = JournalAdmissionFence::from_verified_evidence(
        &scope,
        [
            JournalRecordFence::from_platform(ACCOUNT, &account, &["status", "session_epoch"])
                .unwrap(),
            JournalRecordFence::from_platform(
                AUTHENTICATED_SESSION,
                &session,
                &["actor_id", "active"],
            )
            .unwrap(),
        ],
        [
            JournalRecordFence::from_book(BOOK, "book", &book, &["organisation_id"]).unwrap(),
            JournalRecordFence::from_book(MEMBER, "book", &member, &["status", "role"]).unwrap(),
        ],
    )
    .unwrap();
    let revision = sha256_hex(b"policy");
    let envelope = "verified envelope fixture";
    Records::new(&graph, SECURITY_AUTHORITY).initialize_security_authority(
        &scope,
        &json!({"id": security_authority_head_id("book"), "revision": revision, "envelope": envelope}),
        unix_seconds().unwrap() + 60,
    ).unwrap();
    let guard = |key| {
        let now = unix_microseconds().unwrap();
        JournalSecurityGuard::from_authorised_command(
            &scope,
            &revision,
            &sha256_hex(envelope.as_bytes()),
            &sha256_hex(b"command"),
            now,
            now + 60_000_000,
            key,
        )
        .unwrap()
        .with_admission(&scope, &admission)
        .unwrap()
    };
    let journal = Records::new(&graph, JOURNAL_ENTRY);
    let make = |id: &str, predecessor: &str, stamp: &str, guard: &JournalSecurityGuard| {
        journal.append_protected_journal(
            &scope,
            &json!({"id": id, "prev_hash": predecessor, "entry_hash": stamp,
                "status": "posted", "entry_date": "2025-12-31"}),
            &[
                json!({"account_number": "1000", "debit": "10"}),
                json!({"account_number": "2000", "credit": "10"}),
            ],
            false,
            guard,
        )
    };

    let initial = guard("first");
    make(
        "entry",
        &graph.store_journal_tip(&scope).unwrap(),
        "stamp-first",
        &initial,
    )
    .unwrap();
    assert!(graph
        .store_recover_protected_journal(&scope, &initial)
        .unwrap()
        .is_some());

    let waiting = guard("second");
    memberships
        .update("book", "membership", &json!({"role": "viewer"}))
        .unwrap();
    assert!(matches!(
        make("second-entry", "stamp-first", "stamp-second", &waiting),
        Err(StoreError::Forbidden(_))
    ));
    assert!(matches!(
        graph.store_recover_protected_journal(&scope, &initial),
        Err(StoreError::Forbidden(_))
    ));

    memberships
        .update("book", "membership", &json!({"role": "owner"}))
        .unwrap();
    sessions
        .update("session", &json!({"active": false}))
        .unwrap();
    assert!(matches!(
        make("second-entry", "stamp-first", "stamp-second", &waiting),
        Err(StoreError::Forbidden(_))
    ));
    assert!(matches!(
        graph.store_recover_protected_journal(&scope, &initial),
        Err(StoreError::Forbidden(_))
    ));
    assert_eq!(journal.list(&scope, 10).unwrap().len(), 1);
    assert_eq!(
        Records::new(&graph, JOURNAL_SECURITY_EVIDENCE)
            .list(&scope, 10)
            .unwrap()
            .len(),
        1
    );
}

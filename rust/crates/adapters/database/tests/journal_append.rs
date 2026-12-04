#![forbid(unsafe_code)]

use std::sync::Barrier;

use serde_json::{json, Value};
use vimbai_ledger_core::hash_chain::GENESIS_HASH;
use vimbai_store::postgres::PostgresGraph;
use vimbai_store::sqlite::SqliteGraph;
use vimbai_store::{
    BookScope, Graph, Records, StoreError, CLOSED_PERIOD, JOURNAL_DRAFT, JOURNAL_DRAFT_LINE,
    JOURNAL_ENTRY, JOURNAL_LINE,
};
use vimbai_test_support::TestSchema;

fn post(
    store: &impl Graph,
    scope: &BookScope,
    id: &str,
    predecessor: &str,
) -> Result<Value, StoreError> {
    Records::new(store, JOURNAL_ENTRY).create_with_children(
        scope,
        &json!({"id": id, "prev_hash": predecessor, "entry_date": "2026-11-01", "entry_hash": format!("stamp-{id}")}),
        JOURNAL_LINE,
        &[json!({"debit": "25.000000"}), json!({"credit": "25.000000"})],
        "entry_id",
    )
}

fn check_conflicting_appends(left: &(impl Graph + Sync), right: &(impl Graph + Sync)) {
    let book = BookScope::new("writer", "same-book");
    let barrier = Barrier::new(2);
    let (one, two) = std::thread::scope(|threads| {
        let one = threads.spawn(|| {
            barrier.wait();
            post(left, &book, "one", "genesis")
        });
        let two = threads.spawn(|| {
            barrier.wait();
            post(right, &book, "two", "genesis")
        });
        (
            one.join().expect("first writer"),
            two.join().expect("second writer"),
        )
    });
    let written = match (one, two) {
        (Ok(entry), Err(StoreError::Conflict(_))) | (Err(StoreError::Conflict(_)), Ok(entry)) => {
            entry
        }
        outcomes => panic!("exactly one successor should commit: {outcomes:?}"),
    };
    let entries = Records::new(left, JOURNAL_ENTRY)
        .list_with_children(&book, 10, JOURNAL_LINE)
        .expect("stored entries");
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["id"], written["id"]);
    assert_eq!(
        entries[0]["lines"].as_array().expect("journal lines").len(),
        2
    );
    assert_eq!(
        Records::new(right, JOURNAL_LINE)
            .list(&book, 10)
            .expect("stored lines")
            .len(),
        2,
        "the losing append must leave no lines",
    );
    let other = BookScope::new("writer", "different-book");
    post(right, &other, "other-book", "genesis").expect("a separate Book starts its own chain");
    let head = written["entry_hash"].as_str().expect("committed stamp");
    post(right, &book, "following", head).expect("the successful posting can be extended");
}

fn check_closure_before_append(one: &impl Graph, two: &impl Graph) {
    let book = BookScope::new("writer", "period-book");
    let periods = Records::new(one, CLOSED_PERIOD);
    let fields = json!({"period": "2026-11", "closes_on": "2026-11-30"});
    let close = periods.create(&book, &fields).expect("close the period");
    let duplicate = Records::new(two, CLOSED_PERIOD).create(&book, &fields);
    assert!(
        matches!(duplicate, Err(StoreError::Conflict(_))),
        "{duplicate:?}"
    );
    let refused = post(two, &book, "late", "genesis");
    assert!(
        matches!(refused, Err(StoreError::Conflict(_))),
        "{refused:?}"
    );
    for family in [JOURNAL_ENTRY, JOURNAL_LINE] {
        assert!(Records::new(two, family)
            .list(&book, 10)
            .expect("list the journal")
            .is_empty());
    }
    periods
        .update(
            &book,
            close["id"].as_str().expect("close ID"),
            &json!({"reopened_on": "2026-12-01"}),
        )
        .expect("reopen the period");
    post(two, &book, "after-reopening", "genesis").expect("a reopened period accepts an append");
}

fn check_posting_identity(one: &impl Graph, two: &impl Graph) {
    let book = BookScope::new("writer", "posting-identity");
    let other = BookScope::new("writer", "another-posting-identity");
    let post = |store: &dyn Graph,
                scope: &BookScope,
                id: &str,
                predecessor,
                source,
                reference,
                reversal: Option<&str>,
                unique| {
        let mut fields = json!({
            "id": id, "prev_hash": predecessor, "entry_hash": format!("stamp-{id}"),
            "entry_date": "2026-11-01", "status": "posted", "source_module": source,
            "reference_number": reference,
        });
        if let Some(original) = reversal {
            fields["reverses_entry_id"] = json!(original);
        }
        let mirror = reversal.is_some() && id != "incorrect-inverse";
        let (debited, credited) = if mirror {
            ("4000", "1000")
        } else {
            ("1000", "4000")
        };
        Records::new(store, JOURNAL_ENTRY).append_journal(
            scope,
            &fields,
            &[
                json!({"account_number": debited, "debit": "9007199254740993.000001"}),
                json!({"account_number": credited, "credit": "9007199254740993.000001"}),
            ],
            unique,
        )
    };

    post(
        one,
        &book,
        "original",
        GENESIS_HASH,
        "Payroll",
        "NOV",
        None,
        true,
    )
    .unwrap();
    let duplicate = post(
        two,
        &book,
        "duplicate",
        "stamp-original",
        "Payroll",
        "NOV",
        None,
        true,
    );
    assert!(
        matches!(duplicate, Err(StoreError::Conflict(ref reason)) if reason.contains("source reference"))
    );
    post(
        two,
        &book,
        "different-source",
        "stamp-original",
        "Banking",
        "NOV",
        None,
        true,
    )
    .unwrap();
    post(
        two,
        &other,
        "other-original",
        GENESIS_HASH,
        "Payroll",
        "NOV",
        None,
        true,
    )
    .unwrap();

    let crossed = post(
        one,
        &other,
        "crossed",
        "stamp-other-original",
        "Manual",
        "",
        Some("original"),
        false,
    );
    assert!(
        matches!(crossed, Err(StoreError::Conflict(ref reason)) if reason.contains("posted original"))
    );
    let incorrect = post(
        one,
        &book,
        "incorrect-inverse",
        "stamp-different-source",
        "Manual",
        "NOV",
        Some("original"),
        false,
    );
    assert!(
        matches!(incorrect, Err(StoreError::Conflict(ref reason)) if reason.contains("mirror every line"))
    );
    post(
        one,
        &book,
        "inverse",
        "stamp-different-source",
        "Manual",
        "NOV",
        Some("original"),
        false,
    )
    .unwrap();
    let repeated = post(
        two,
        &book,
        "second-inverse",
        "stamp-inverse",
        "Manual",
        "NOV",
        Some("original"),
        false,
    );
    assert!(
        matches!(repeated, Err(StoreError::Conflict(ref reason)) if reason.contains("already been reversed"))
    );
    post(
        two,
        &book,
        "manual-repeat",
        "stamp-inverse",
        "Manual",
        "NOV",
        None,
        false,
    )
    .unwrap();

    assert_eq!(
        Records::new(one, JOURNAL_ENTRY)
            .list(&book, 10)
            .unwrap()
            .len(),
        4
    );
    assert_eq!(
        Records::new(one, JOURNAL_LINE)
            .list(&book, 10)
            .unwrap()
            .len(),
        8
    );
    assert_eq!(
        Records::new(two, JOURNAL_ENTRY)
            .list(&other, 10)
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        Records::new(two, JOURNAL_LINE)
            .list(&other, 10)
            .unwrap()
            .len(),
        2
    );
}

fn check_authoritative_tip(one: &impl Graph, two: &impl Graph) {
    let book = BookScope::new("writer", "book-tip");
    let other = BookScope::new("writer", "other-tip-book");
    let append = |store: &dyn Graph, scope: &BookScope, id, predecessor, created_at| {
        Records::new(store, JOURNAL_ENTRY).append_journal(
            scope,
            &json!({
                "id": id, "prev_hash": predecessor, "entry_hash": format!("stamp-{id}"),
                "entry_date": "2026-11-01", "created_at": created_at, "status": "posted",
            }),
            &[
                json!({"debit": "25.000000"}),
                json!({"credit": "25.000000"}),
            ],
            false,
        )
    };
    assert!(matches!(
        append(two, &book, "phantom", "unknown", "2026-11-01"),
        Err(StoreError::Conflict(_))
    ));
    append(one, &book, "later-clock", GENESIS_HASH, "2026-11-03").unwrap();
    append(
        two,
        &book,
        "earlier-clock",
        "stamp-later-clock",
        "2026-11-02",
    )
    .unwrap();
    assert_eq!(one.store_journal_tip(&book).unwrap(), "stamp-earlier-clock");
    assert_eq!(two.store_journal_tip(&other).unwrap(), GENESIS_HASH);
    assert!(matches!(
        append(one, &other, "alien", "stamp-earlier-clock", "2026-11-04"),
        Err(StoreError::Conflict(_))
    ));
    append(
        one,
        &book,
        "following-clock-skew",
        "stamp-earlier-clock",
        "2026-11-05",
    )
    .unwrap();
    assert_eq!(
        two.store_journal_tip(&book).unwrap(),
        "stamp-following-clock-skew"
    );
    assert_eq!(
        Records::new(one, JOURNAL_ENTRY)
            .list(&book, 10)
            .unwrap()
            .len(),
        3
    );
    assert!(Records::new(two, JOURNAL_ENTRY)
        .list(&other, 10)
        .unwrap()
        .is_empty());
}

fn check_malformed_history(one: &impl Graph, two: &impl Graph) {
    let cycle = BookScope::new("writer", "cycle-book");
    post(one, &cycle, "cycle-one", "stamp-cycle-two").unwrap();
    post(two, &cycle, "cycle-two", "stamp-cycle-one").unwrap();
    assert!(matches!(
        one.store_journal_tip(&cycle),
        Err(StoreError::Conflict(ref reason)) if reason.contains("no unlinked tip")
    ));

    let disconnected = BookScope::new("writer", "disconnected-book");
    post(one, &disconnected, "root", GENESIS_HASH).unwrap();
    post(two, &disconnected, "orphan", "missing-parent").unwrap();
    assert!(matches!(
        two.store_journal_tip(&disconnected),
        Err(StoreError::Conflict(ref reason)) if reason.contains("multiple unlinked tips")
    ));
}

fn check_draft_promotion(one: &(impl Graph + Sync), two: &(impl Graph + Sync)) {
    let book = BookScope::new("writer", "draft-promotion");
    let draft = Records::new(one, JOURNAL_DRAFT);
    let journal = Records::new(two, JOURNAL_ENTRY);
    let lines = [json!({"debit": "25"}), json!({"credit": "25"})];
    let original = draft
        .create_with_children(
            &book,
            &json!({"id": "draft-to-post", "description": "original"}),
            JOURNAL_DRAFT_LINE,
            &lines,
            "draft_id",
        )
        .unwrap();
    let id = original["id"].as_str().unwrap();
    let previous = draft
        .get_with_children(&book, id, JOURNAL_DRAFT_LINE)
        .unwrap();
    draft
        .update(&book, id, &json!({"description": "edited"}))
        .unwrap();
    let current = draft
        .get_with_children(&book, id, JOURNAL_DRAFT_LINE)
        .unwrap();
    let mut posted = json!({
        "id": id, "description": "edited", "status": "posted", "entry_date": "2026-11-04",
        "prev_hash": GENESIS_HASH, "entry_hash": "draft-stamp",
    });

    assert!(matches!(
        journal.promote_journal_draft(&book, &previous, &posted, &lines, false),
        Err(StoreError::Conflict(ref message)) if message.contains("draft changed")
    ));
    assert_eq!(
        draft
            .get_with_children(&book, id, JOURNAL_DRAFT_LINE)
            .unwrap(),
        current
    );
    assert!(journal.get(&book, id).is_err());

    // Force the insert to fail after the adapter has removed the draft inside the transaction.
    journal.create(&book, &json!({"id": id})).unwrap();
    assert!(journal
        .promote_journal_draft(&book, &current, &posted, &lines, false)
        .is_err());
    assert_eq!(
        draft
            .get_with_children(&book, id, JOURNAL_DRAFT_LINE)
            .unwrap(),
        current
    );

    let fresh = draft
        .create_with_children(
            &book,
            &json!({"id": "fresh-draft", "description": "edited"}),
            JOURNAL_DRAFT_LINE,
            &lines,
            "draft_id",
        )
        .unwrap();
    let id = fresh["id"].as_str().unwrap().to_owned();
    let fresh = draft
        .get_with_children(&book, &id, JOURNAL_DRAFT_LINE)
        .unwrap();
    posted["id"] = json!(id);
    let barrier = Barrier::new(2);
    let promoted = std::thread::scope(|threads| {
        let left = threads.spawn(|| {
            barrier.wait();
            Records::new(one, JOURNAL_ENTRY)
                .promote_journal_draft(&book, &fresh, &posted, &lines, false)
        });
        let right = threads.spawn(|| {
            barrier.wait();
            journal.promote_journal_draft(&book, &fresh, &posted, &lines, false)
        });
        match (left.join().unwrap(), right.join().unwrap()) {
            (Ok(posted), Err(StoreError::Conflict(_)))
            | (Err(StoreError::Conflict(_)), Ok(posted)) => posted,
            outcomes => panic!("only one promotion should commit: {outcomes:?}"),
        }
    });
    assert_eq!(promoted["id"], id);
    assert!(matches!(draft.get(&book, &id), Err(StoreError::NotFound)));
    for line in fresh["lines"].as_array().unwrap() {
        assert!(matches!(
            Records::new(one, JOURNAL_DRAFT_LINE).get(&book, line["id"].as_str().unwrap()),
            Err(StoreError::NotFound)
        ));
    }
    assert_eq!(
        journal.get_with_children(&book, &id, JOURNAL_LINE).unwrap()["lines"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert!(journal
        .promote_journal_draft(&book, &fresh, &posted, &lines, false)
        .is_err());
    let entries = journal.list(&book, 10).unwrap();
    assert_eq!(
        entries
            .iter()
            .filter(|entry| entry["status"] == "posted")
            .count(),
        1
    );
}

fn check_expense_receipt_rollback(store: &impl Graph) {
    use vimbai_store::{ExpensePosting, CASH_BANK_ACCOUNT, CASH_ENTRY, EXPENSES_JOURNAL};

    let scope = BookScope::new("writer", "expense-rollback");
    let accounts = Records::new(store, CASH_BANK_ACCOUNT);
    accounts
        .create(
            &scope,
            &json!({
                "id": "rollback-account", "account_code": "cash", "current_balance": "500.000000",
            }),
        )
        .unwrap();

    let receipt = json!({"id": "existing-expense-receipt", "total_amount": "25.00"});
    Records::new(store, EXPENSES_JOURNAL)
        .create(&scope, &receipt)
        .unwrap();
    let journal = Records::new(store, JOURNAL_ENTRY);
    let posting = json!({
        "id": "rolled-back-expense", "entry_date": "2026-11-15",
        "entry_hash": "stamped-expense", "prev_hash": GENESIS_HASH,
        "source_module": "ExpensesJournal", "reference_number": "rollback",
    });
    let lines = [json!({"debit": "25.00"}), json!({"credit": "25.00"})];
    let expense = ExpensePosting {
        receipt,
        cash: Some(json!({"bank_account": "cash", "base_amount": "25.00"})),
    };

    // The receipt collision is the final write, after the balance and cash entry.
    assert!(journal
        .append_expense(&scope, &posting, &lines, expense)
        .is_err());
    assert!(journal.list(&scope, 10).unwrap().is_empty());
    assert!(Records::new(store, JOURNAL_LINE)
        .list(&scope, 10)
        .unwrap()
        .is_empty());
    assert!(Records::new(store, CASH_ENTRY)
        .list(&scope, 10)
        .unwrap()
        .is_empty());
    assert_eq!(
        accounts.get(&scope, "rollback-account").unwrap()["current_balance"],
        "500.000000"
    );
    assert_eq!(
        Records::new(store, EXPENSES_JOURNAL)
            .list(&scope, 10)
            .unwrap()
            .len(),
        1
    );
}

fn check_opening_receipt_rollback(store: &impl Graph) {
    use vimbai_store::OPENING_BALANCE;
    let scope = BookScope::new("writer", "opening-rollback");
    let different_book = BookScope::new("writer", "other-opening-book");
    let receipt = json!({"id": "existing-opening-receipt"});
    Records::new(store, OPENING_BALANCE)
        .create(&different_book, &receipt)
        .unwrap();
    let journal = Records::new(store, JOURNAL_ENTRY);
    let posting = json!({
        "id": "rolled-back-opening", "entry_date": "2026-01-01",
        "entry_hash": "stamped-opening", "prev_hash": GENESIS_HASH,
        "source_module": "OpeningBalances", "reference_number": "OPENING",
    });
    let lines = [json!({"debit": "25.00"}), json!({"credit": "25.00"})];

    // The receipt insert fails after the journal and lines have been staged.
    assert!(journal
        .append_opening_balance(&scope, &posting, &lines, receipt)
        .is_err());
    assert!(journal.list(&scope, 10).unwrap().is_empty());
    assert!(Records::new(store, JOURNAL_LINE)
        .list(&scope, 10)
        .unwrap()
        .is_empty());
    assert!(Records::new(store, OPENING_BALANCE)
        .list(&scope, 10)
        .unwrap()
        .is_empty());
    assert_eq!(
        Records::new(store, OPENING_BALANCE)
            .list(&different_book, 10)
            .unwrap()
            .len(),
        1
    );
}

fn check_depreciation_stamp_rollback(store: &impl Graph) {
    use vimbai_store::DEPRECIATION_ENTRY;
    let scope = BookScope::new("writer", "depreciation-rollback");
    let original = Records::new(store, DEPRECIATION_ENTRY)
        .create(
            &scope,
            &json!({
                "id": "blocked-register-stamp", "asset_id": "vehicle", "period": "2026-01",
                "depreciation_amount": "25.00",
            }),
        )
        .unwrap();
    let posting = json!({
        "id": "rolled-back-depreciation", "status": "posted", "entry_date": "2026-01-31",
        "entry_hash": "stamped-depreciation", "prev_hash": GENESIS_HASH,
        "source_module": "Depreciation", "reference_number": "DEP-vehicle-2026-01",
    });
    let lines = [
        json!({"account_number": "expense", "debit": "25.00"}),
        json!({"account_number": "accumulated", "credit": "25.00"}),
    ];
    let journal = Records::new(store, JOURNAL_ENTRY);
    assert!(matches!(
        journal.append_depreciation(&scope, &posting, &lines, original.clone()),
        Err(StoreError::Graph(_))
    ));
    assert!(journal.list(&scope, 10).unwrap().is_empty());
    assert!(Records::new(store, JOURNAL_LINE)
        .list(&scope, 10)
        .unwrap()
        .is_empty());
    assert_eq!(
        Records::new(store, DEPRECIATION_ENTRY)
            .get(&scope, "blocked-register-stamp")
            .unwrap(),
        original
    );
}

#[test]
fn sqlite_depreciation_row_stamp_failure_rolls_back_its_journal() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("depreciation.sqlite");
    let store = SqliteGraph::open(&path).unwrap();
    rusqlite::Connection::open(&path)
        .unwrap()
        .execute_batch(
            "CREATE TRIGGER fail_register_stamp BEFORE UPDATE ON records
         WHEN OLD.id = 'blocked-register-stamp'
         BEGIN SELECT RAISE(ABORT, 'register stamp fault'); END;",
        )
        .unwrap();
    check_depreciation_stamp_rollback(&store);
    drop(store);
    let reopened = SqliteGraph::open(&path).unwrap();
    let scope = BookScope::new("writer", "depreciation-rollback");
    assert!(Records::new(&reopened, JOURNAL_ENTRY)
        .list(&scope, 10)
        .unwrap()
        .is_empty());
}

#[test]
fn postgres_depreciation_row_stamp_failure_rolls_back_its_journal() {
    let Some(database) = TestSchema::open("depreciation_stamp_fault") else {
        eprintln!(
            "postgres depreciation stamp fault test skipped: VIMBAI_TEST_POSTGRES is not set"
        );
        return;
    };
    let store = PostgresGraph::connect(database.dsn(), 1).unwrap();
    postgres::Client::connect(database.dsn(), postgres::NoTls)
        .unwrap()
        .batch_execute(
            "CREATE FUNCTION fail_register_stamp() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN RAISE EXCEPTION 'register stamp fault'; END; $$;
         CREATE TRIGGER fail_register_stamp BEFORE UPDATE ON store_records FOR EACH ROW
         WHEN (OLD.id = 'blocked-register-stamp') EXECUTE FUNCTION fail_register_stamp();",
        )
        .unwrap();
    check_depreciation_stamp_rollback(&store);
}

#[test]
fn sqlite_fences_journal_appends_and_period_closes_across_connections() {
    let dir = tempfile::tempdir().expect("temporary store directory");
    let path = dir.path().join("journal.sqlite");
    let left = SqliteGraph::open(&path).expect("first writer");
    let right = SqliteGraph::open(&path).expect("second writer");
    check_conflicting_appends(&left, &right);
    check_closure_before_append(&left, &right);
    check_posting_identity(&left, &right);
    check_authoritative_tip(&left, &right);
    check_malformed_history(&left, &right);
    check_draft_promotion(&left, &right);
    check_expense_receipt_rollback(&left);
    check_opening_receipt_rollback(&left);
}

#[test]
fn postgres_fences_journal_appends_and_period_closes_across_connections() {
    let Some(database) = TestSchema::open("vimbai_journal_append") else {
        eprintln!("postgres journal append: skipped, VIMBAI_TEST_POSTGRES is not set");
        return;
    };
    let left = PostgresGraph::connect(database.dsn(), 1).expect("first writer");
    let right = PostgresGraph::connect(database.dsn(), 1).expect("second writer");
    check_conflicting_appends(&left, &right);
    check_closure_before_append(&left, &right);
    check_posting_identity(&left, &right);
    check_authoritative_tip(&left, &right);
    check_malformed_history(&left, &right);
    check_draft_promotion(&left, &right);
    check_expense_receipt_rollback(&left);
    check_opening_receipt_rollback(&left);
}

fn check_accrual_reversal_rollback(store: &impl Graph) {
    use vimbai_store::ACCRUAL;
    let scope = BookScope::new("writer", "accrual-rollback");
    let records = Records::new(store, JOURNAL_ENTRY);
    let original = json!({
        "id": "accrual-estimate", "entry_date": "2026-11-30", "status": "posted",
        "entry_hash": "original-hash", "prev_hash": GENESIS_HASH,
        "source_module": "AccrualsJournal", "reference_number": "ACR-2026-11-expense",
    });
    records
        .append_journal(
            &scope,
            &original,
            &[
                json!({"account_number": "expense", "debit": "25"}),
                json!({"account_number": "accrued", "credit": "25"}),
            ],
            true,
        )
        .unwrap();
    let accruals = Records::new(store, ACCRUAL);
    let accrual = accruals
        .create(
            &scope,
            &json!({
                "id": "blocked-accrual-stamp", "journal_entry_id": "accrual-estimate"
            }),
        )
        .unwrap();
    let reversal = json!({
        "id": "test-reversal", "entry_date": "2026-12-01", "status": "posted",
        "entry_hash": "reversal-hash", "prev_hash": "original-hash",
        "source_module": "Manual", "reverses_entry_id": "accrual-estimate",
    });
    let result = records.append_accrual_reversal(
        &scope,
        &reversal,
        &[
            json!({"account_number": "expense", "credit": "25"}),
            json!({"account_number": "accrued", "debit": "25"}),
        ],
        accrual.clone(),
    );
    assert!(matches!(result, Err(StoreError::Graph(_))), "{result:?}");
    assert_eq!(records.list(&scope, 10).unwrap().len(), 1);
    assert_eq!(
        Records::new(store, JOURNAL_LINE)
            .list(&scope, 10)
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        accruals.get(&scope, "blocked-accrual-stamp").unwrap(),
        accrual
    );
}

#[test]
fn sqlite_accrual_reversal_stamp_failure_leaves_original_active() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("accrual.sqlite");
    let store = SqliteGraph::open(&path).unwrap();
    rusqlite::Connection::open(&path)
        .unwrap()
        .execute_batch(
            "CREATE TRIGGER fail_accrual_stamp BEFORE UPDATE ON records
         WHEN OLD.id = 'blocked-accrual-stamp'
         BEGIN SELECT RAISE(ABORT, 'accrual stamp fault'); END;",
        )
        .unwrap();
    check_accrual_reversal_rollback(&store);
    drop(store);
    let reopened = SqliteGraph::open(&path).unwrap();
    let scope = BookScope::new("writer", "accrual-rollback");
    assert_eq!(
        Records::new(&reopened, JOURNAL_ENTRY)
            .list(&scope, 10)
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn postgres_accrual_reversal_stamp_failure_leaves_original_active() {
    let Some(database) = TestSchema::open("accrual_reversal_fault") else {
        eprintln!("postgres accrual stamp fault test skipped: VIMBAI_TEST_POSTGRES is not set");
        return;
    };
    let store = PostgresGraph::connect(database.dsn(), 1).unwrap();
    postgres::Client::connect(database.dsn(), postgres::NoTls)
        .unwrap()
        .batch_execute(
            "CREATE FUNCTION fail_accrual_stamp() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN RAISE EXCEPTION 'accrual stamp fault'; END; $$;
         CREATE TRIGGER fail_accrual_stamp BEFORE UPDATE ON store_records FOR EACH ROW
         WHEN (OLD.id = 'blocked-accrual-stamp') EXECUTE FUNCTION fail_accrual_stamp();",
        )
        .unwrap();
    check_accrual_reversal_rollback(&store);
}

fn check_initial_accrual_rollback(store: &impl Graph) {
    use vimbai_store::ACCRUAL;

    let book = BookScope::new("writer", "accrual-create-rollback");
    let journals = Records::new(store, JOURNAL_ENTRY);
    let entry = json!({
        "id": "estimate", "entry_date": "2026-11-30", "status": "posted",
        "entry_hash": "accrual-stamp", "prev_hash": GENESIS_HASH,
        "source_module": "AccrualsJournal", "reference_number": "ACR-2026-11-expense",
    });
    let lines = [
        json!({"account_number": "expense", "debit": "25"}),
        json!({"account_number": "accrued", "credit": "25"}),
    ];
    let mut accrual = json!({
        "id": "blocked-accrual-create", "period": "2026-11", "entry_date": "2026-11-30",
        "expense_account": "expense", "accrued_account": "accrued", "amount": "26",
    });
    assert!(matches!(
        journals.append_accrual(&book, &entry, &lines, accrual.clone()),
        Err(StoreError::Invalid(_))
    ));
    accrual["amount"] = json!("25");
    let result = journals.append_accrual(&book, &entry, &lines, accrual.clone());
    assert!(matches!(result, Err(StoreError::Graph(_))), "{result:?}");
    assert_eq!(store.store_journal_tip(&book).unwrap(), GENESIS_HASH);
    for kind in [JOURNAL_ENTRY, JOURNAL_LINE, ACCRUAL] {
        assert!(Records::new(store, kind)
            .list(&book, 10)
            .unwrap()
            .is_empty());
    }
    accrual["id"] = json!("working-accrual");
    let saved = journals
        .append_accrual(&book, &entry, &lines, accrual)
        .unwrap();
    assert_eq!(saved["journal_entry_id"], "estimate");
    assert_eq!(store.store_journal_tip(&book).unwrap(), "accrual-stamp");
}

#[test]
fn sqlite_initial_accrual_receipt_failure_rolls_back_the_journal() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("initial-accrual.sqlite");
    let store = SqliteGraph::open(&path).unwrap();
    rusqlite::Connection::open(&path)
        .unwrap()
        .execute_batch(
            "CREATE TRIGGER fail_accrual_create BEFORE INSERT ON records
         WHEN NEW.id = 'blocked-accrual-create'
         BEGIN SELECT RAISE(ABORT, 'accrual receipt failed'); END;",
        )
        .unwrap();
    check_initial_accrual_rollback(&store);
    drop(store);
    let reopened = SqliteGraph::open(&path).unwrap();
    let book = BookScope::new("writer", "accrual-create-rollback");
    assert_eq!(
        Records::new(&reopened, vimbai_store::ACCRUAL)
            .list(&book, 10)
            .unwrap()
            .len(),
        1
    );
    assert_eq!(reopened.store_journal_tip(&book).unwrap(), "accrual-stamp");
}

#[test]
fn postgres_initial_accrual_receipt_failure_rolls_back_the_journal() {
    let Some(database) = TestSchema::open("initial_accrual_fault") else {
        eprintln!(
            "postgres initial accrual receipt fault test skipped: VIMBAI_TEST_POSTGRES is not set"
        );
        return;
    };
    let store = PostgresGraph::connect(database.dsn(), 1).unwrap();
    postgres::Client::connect(database.dsn(), postgres::NoTls)
        .unwrap()
        .batch_execute(
            "CREATE FUNCTION fail_accrual_create() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN RAISE EXCEPTION 'accrual receipt failed'; END; $$;
         CREATE TRIGGER fail_accrual_create BEFORE INSERT ON store_records FOR EACH ROW
         WHEN (NEW.id = 'blocked-accrual-create') EXECUTE FUNCTION fail_accrual_create();",
        )
        .unwrap();
    check_initial_accrual_rollback(&store);
}

fn check_prepayment_release_rollback(store: &impl Graph) {
    use vimbai_store::PREPAYMENT;

    let scope = BookScope::new("writer", "prepayment-release-fault");
    let prepayments = Records::new(store, PREPAYMENT);
    let before = prepayments
        .create(
            &scope,
            &json!({
                "id": "blocked-prepayment", "reference_number": "INS", "total_amount": "25.00",
                "expense_account": "expense", "prepaid_account": "prepaid", "released": [],
                "schedule": [{"period": "2026-11", "amount": "25"}],
            }),
        )
        .unwrap();
    let result = Records::new(store, JOURNAL_ENTRY).append_prepayment_release(
        &scope,
        &json!({
            "id": "release", "entry_date": "2026-11-30", "status": "posted", "entry_hash": "release-hash",
            "prev_hash": GENESIS_HASH, "source_module": "PrepaymentsJournal", "reference_number": "PRE-INS-2026-11",
        }),
        &[
            json!({"account_number": "expense", "debit": "25"}),
            json!({"account_number": "prepaid", "credit": "25"}),
        ],
        "blocked-prepayment".to_owned(),
        "2026-11".to_owned(),
    );
    assert!(matches!(result, Err(StoreError::Graph(_))), "{result:?}");
    assert_eq!(
        prepayments.get(&scope, "blocked-prepayment").unwrap(),
        before
    );
    for kind in [JOURNAL_ENTRY, JOURNAL_LINE] {
        assert!(Records::new(store, kind)
            .list(&scope, 10)
            .unwrap()
            .is_empty());
    }
    assert_eq!(store.store_journal_tip(&scope).unwrap(), GENESIS_HASH);
}

#[test]
fn sqlite_prepayment_receipt_failure_rolls_back_the_release() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("prepayment.sqlite");
    let store = SqliteGraph::open(&path).unwrap();
    rusqlite::Connection::open(&path)
        .unwrap()
        .execute_batch(
            "CREATE TRIGGER fail_release BEFORE UPDATE ON records
         WHEN OLD.id = 'blocked-prepayment'
         BEGIN SELECT RAISE(ABORT, 'prepayment release receipt failed'); END;",
        )
        .unwrap();
    check_prepayment_release_rollback(&store);
    drop(store);
    let reopened = SqliteGraph::open(&path).unwrap();
    let scope = BookScope::new("writer", "prepayment-release-fault");
    assert_eq!(reopened.store_journal_tip(&scope).unwrap(), GENESIS_HASH);
}

#[test]
fn postgres_prepayment_receipt_failure_rolls_back_the_release() {
    let Some(database) = TestSchema::open("prepayment_release_fault") else {
        eprintln!(
            "postgres prepayment receipt fault test skipped: VIMBAI_TEST_POSTGRES is not set"
        );
        return;
    };
    let store = PostgresGraph::connect(database.dsn(), 1).unwrap();
    postgres::Client::connect(database.dsn(), postgres::NoTls)
        .unwrap()
        .batch_execute(
            "CREATE FUNCTION fail_release() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN RAISE EXCEPTION 'prepayment release receipt failed'; END; $$;
         CREATE TRIGGER fail_release BEFORE UPDATE ON store_records FOR EACH ROW
         WHEN (OLD.id = 'blocked-prepayment') EXECUTE FUNCTION fail_release();",
        )
        .unwrap();
    check_prepayment_release_rollback(&store);
}

fn check_initial_prepayment_rollback(store: &impl Graph) {
    use vimbai_store::{ExpensePosting, CASH_BANK_ACCOUNT, CASH_ENTRY, PREPAYMENT};
    let scope = BookScope::new("writer", "prepay-rollback");
    let accounts = Records::new(store, CASH_BANK_ACCOUNT);
    accounts
        .create(
            &scope,
            &json!({
                "id": "bank-id", "account_code": "bank", "account_number": "1010",
                "current_balance": "500.000000",
            }),
        )
        .unwrap();
    let receipt = json!({
        "id": "blocked-prepay", "reference_number": "PREPAY", "total_amount": "25.00",
        "prepaid_account": "1300", "money_account": "1010", "paid_from": "bank",
        "released": [], "schedule": [{"period": "2026-11", "amount": "25"}],
    });
    let prepayments = Records::new(store, PREPAYMENT);
    prepayments.create(&scope, &receipt).unwrap();
    let journal = Records::new(store, JOURNAL_ENTRY);
    let entry = json!({
        "id": "prepay-journal", "entry_date": "2026-11-30", "status": "posted",
        "entry_hash": "prepay-stamp", "prev_hash": GENESIS_HASH,
        "source_module": "PrepaymentsJournal", "reference_number": "PREPAY",
    });
    let result = journal.append_prepayment(
        &scope,
        &entry,
        &[
            json!({"account_number": "1300", "debit": "25.00"}),
            json!({"account_number": "1010", "credit": "25.00"}),
        ],
        ExpensePosting {
            receipt,
            cash: Some(json!({
                "bank_account": "bank", "account_code": "1300", "entry_date": "2026-11-30",
                "voucher_number": "PREPAY", "status": "posted", "book_type": "payments",
                "is_debit": false, "base_amount": "25.00",
            })),
        },
    );
    assert!(matches!(result, Err(StoreError::Graph(_))), "{result:?}");
    for kind in [JOURNAL_ENTRY, JOURNAL_LINE, CASH_ENTRY] {
        assert!(Records::new(store, kind)
            .list(&scope, 10)
            .unwrap()
            .is_empty());
    }
    assert_eq!(prepayments.list(&scope, 10).unwrap().len(), 1);
    assert_eq!(
        accounts.get(&scope, "bank-id").unwrap()["current_balance"],
        "500.000000"
    );
    assert_eq!(store.store_journal_tip(&scope).unwrap(), GENESIS_HASH);
}

#[test]
fn sqlite_initial_prepayment_receipt_failure_rolls_back_cash_and_journal() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("initial-prepayment.sqlite");
    let store = SqliteGraph::open(&path).unwrap();
    check_initial_prepayment_rollback(&store);
    drop(store);
    let reopened = SqliteGraph::open(&path).unwrap();
    let scope = BookScope::new("writer", "prepay-rollback");
    assert_eq!(reopened.store_journal_tip(&scope).unwrap(), GENESIS_HASH);
}

#[test]
fn postgres_initial_prepayment_receipt_failure_rolls_back_cash_and_journal() {
    let Some(database) = TestSchema::open("initial_prepayment_rollback") else {
        eprintln!(
            "postgres initial prepayment fault test skipped: VIMBAI_TEST_POSTGRES is not set"
        );
        return;
    };
    let store = PostgresGraph::connect(database.dsn(), 1).unwrap();
    check_initial_prepayment_rollback(&store);
}

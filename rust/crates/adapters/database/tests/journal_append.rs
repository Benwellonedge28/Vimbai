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

/// A close decided against an older history of its month is refused once a person has closed and reopened it meanwhile.
fn check_stale_close_after_reopening(one: &impl Graph, two: &impl Graph) {
    let book = BookScope::new("clock", "reopened-book");
    // the clock reads the month's history on the first handle: nothing has closed it yet
    let seen = Records::new(one, CLOSED_PERIOD)
        .list(&book, 10)
        .expect("the history")
        .len();
    assert_eq!(seen, 0);
    // a person closes it and reopens it through the second handle
    let person = Records::new(two, CLOSED_PERIOD);
    let closed = person
        .create(
            &book,
            &json!({"period": "2026-10", "closes_on": "2026-11-01"}),
        )
        .expect("the person closes October");
    person
        .update(
            &book,
            closed["id"].as_str().expect("close ID"),
            &json!({"reopened_on": "2026-11-03", "reopen_reason": "a late bill"}),
        )
        .expect("and reopens it");
    // the clock's close, decided before all that, lands now and is refused
    let stale = Records::new(one, CLOSED_PERIOD).create(
        &book,
        &json!({"period": "2026-10", "closes_on": "2026-11-04", "close_history_seen": seen}),
    );
    assert!(matches!(stale, Err(StoreError::Conflict(_))), "{stale:?}");
    let rows = Records::new(one, CLOSED_PERIOD)
        .list(&book, 10)
        .expect("the history");
    assert_eq!(
        rows.len(),
        1,
        "the reopening is the month's whole history: {rows:?}"
    );
    // decided again against the history as it is, a close is a new cycle and is kept
    Records::new(one, CLOSED_PERIOD)
        .create(
            &book,
            &json!({"period": "2026-10", "closes_on": "2026-11-04", "close_history_seen": 1}),
        )
        .expect("a close decided on the current history");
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
    // a month that runs from the 15th to the 14th; the posting below is dated the 1st of November
    let close = |period: &str| {
        let fields = json!({"period": period, "closes_on": "2026-12-20"});
        periods.create(&book, &fields)
    };
    close("2026-11-02/2026-12-01").expect("the days after it");
    close("2026-10-02/2026-10-31").expect("the days before it");
    let around = close("2026-10-15/2026-11-14").expect("the days around it");
    assert!(matches!(
        close("2026-10-15/2026-11-14"),
        Err(StoreError::Conflict(_))
    ));
    let refused = post(two, &book, "late", "genesis");
    assert!(
        matches!(&refused, Err(StoreError::Conflict(why)) if why.contains("2026-10-15/2026-11-14")),
        "{refused:?}"
    );
    periods
        .update(
            &book,
            around["id"].as_str().expect("close ID"),
            &json!({"reopened_on": "2026-12-21"}),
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

fn check_hosted_review_revocation(store: &impl Graph) {
    use vimbai_common::{clock::unix_microseconds, hash::sha256_hex};
    use vimbai_store::{
        journal_admission::{JournalAdmissionFence, JournalRecordFence},
        journal_security::{
            protected_review_vote_id, security_authority_head_id, JournalApprovalGuard,
            JournalSecurityGuard, VerifiedReview,
        },
        shared::SharedRecords,
        PlatformRecords, RecordKind, AUTHENTICATED_SESSION, JOURNAL_APPROVAL_CONSUMPTION,
        JOURNAL_SECURITY_EVIDENCE, PROTECTED_WORKFLOW_INSTANCE, PROTECTED_WORKFLOW_VOTE,
        SECURITY_AUTHORITY,
    };

    let accounts = PlatformRecords::new(store, vimbai_store::PERSON);
    let sessions = PlatformRecords::new(store, AUTHENTICATED_SESSION);
    let books = SharedRecords::new(store, RecordKind::new("SyncBook", "OWNS_SYNC_BOOK"));
    let memberships = SharedRecords::new(
        store,
        RecordKind::new("SyncMembership", "OWNS_SYNC_MEMBERSHIP"),
    );
    for change in [
        "unrelated-field",
        "revoked-session",
        "revoked-membership",
        "changed-epoch",
    ] {
        let scope = BookScope::new(format!("{change}-maker"), change);
        let reviewer = BookScope::new(format!("{change}-reviewer"), change);
        let now = unix_microseconds().unwrap();
        let at = u64::try_from(now / 1_000_000).unwrap();
        let expiry = at + 120;
        let deadline = i64::try_from(expiry).unwrap() * 1_000_000;
        let envelope = "trusted-authority-fixture";
        let envelope_digest = sha256_hex(envelope.as_bytes());
        let revision = sha256_hex(b"revision");
        let command = sha256_hex(b"original-command");
        let key = "review-operation";
        let key_digest = sha256_hex(key.as_bytes());
        let head = security_authority_head_id(change);
        Records::new(store, SECURITY_AUTHORITY)
            .initialize_security_authority(
                &scope,
                &json!({"id": head, "revision": revision, "envelope": envelope}),
                expiry,
            )
            .unwrap();
        let book = books.create(change, &json!({"id": change})).unwrap();
        let admission = |actor: &BookScope| {
            let account = accounts
                .create(&json!({
                    "id": actor.user_id, "status": "active", "session_epoch": "original-epoch",
                }))
                .unwrap();
            let session_id = format!("session-{}", actor.user_id);
            let session = sessions
                .create(&json!({
                    "id": session_id, "active": true, "actor_id": actor.user_id,
                    "credential_epoch": "original-epoch", "expires_at": expiry,
                }))
                .unwrap();
            let member_id = format!("member-{}", actor.user_id);
            let membership = memberships
                .create(
                    change,
                    &json!({
                        "id": member_id, "member_user_id": actor.user_id,
                        "status": "active", "role": "editor",
                    }),
                )
                .unwrap();
            JournalAdmissionFence::from_verified_evidence(
                actor,
                [
                    JournalRecordFence::from_platform(
                        vimbai_store::PERSON,
                        &account,
                        &["status", "session_epoch"],
                    )
                    .unwrap(),
                    JournalRecordFence::from_platform(
                        AUTHENTICATED_SESSION,
                        &session,
                        &["active", "actor_id", "credential_epoch", "expires_at"],
                    )
                    .unwrap(),
                ],
                [
                    JournalRecordFence::from_book(
                        RecordKind::new("SyncBook", "OWNS_SYNC_BOOK"),
                        change,
                        &book,
                        &["organisation_id"],
                    )
                    .unwrap(),
                    JournalRecordFence::from_book(
                        RecordKind::new("SyncMembership", "OWNS_SYNC_MEMBERSHIP"),
                        change,
                        &membership,
                        &["member_user_id", "role", "status"],
                    )
                    .unwrap(),
                ],
            )
            .unwrap()
        };
        let guard = |actor: &BookScope, admission: &JournalAdmissionFence| {
            JournalSecurityGuard::from_authorised_command(
                actor,
                &revision,
                &envelope_digest,
                &command,
                now,
                deadline,
                key,
            )
            .unwrap()
            .with_admission(actor, admission)
            .unwrap()
        };
        let maker_guard = guard(&scope, &admission(&scope));
        let reviewer_guard = guard(&reviewer, &admission(&reviewer));
        let review_id = format!("{change}-review");
        Records::new(store, PROTECTED_WORKFLOW_INSTANCE)
            .create_protected_workflow(
                &scope,
                &json!({
                    "id": review_id, "authority_revision": revision, "command_sha256": command,
                    "operation_key_sha256": key_digest, "expires_at": expiry,
                    "tasks": [{"task_id": "task", "assigned_to_user_id": reviewer.user_id}],
                }),
                &maker_guard,
            )
            .unwrap();
        let votes = Records::new(store, PROTECTED_WORKFLOW_VOTE);
        let vote = json!({
            "id": protected_review_vote_id(&review_id, "task"), "review_id": review_id,
            "task_id": "task", "approved_at": at, "status": "approve",
        });
        let mut forged = vote.clone();
        forged["reviewer_admission_v1"] = json!({"records": []});
        assert!(votes
            .create_protected_workflow(&reviewer, &forged, &reviewer_guard)
            .is_err());
        votes
            .create_protected_workflow(&reviewer, &vote, &reviewer_guard)
            .unwrap();
        let verified = JournalApprovalGuard::from_verified_workflow(
            &scope,
            revision.clone(),
            command.clone(),
            key_digest.clone(),
            deadline,
            "trusted-proof-fixture".into(),
            VerifiedReview {
                id: review_id,
                reviewers: vec![reviewer.user_id.clone()],
                approved_at: at,
                expires_at: expiry,
            },
        )
        .unwrap();
        let guarded = maker_guard.with_workflow_approval(verified).unwrap();
        store
            .store_check_hosted_journal_review(&scope, &guarded)
            .unwrap();
        match change {
            "unrelated-field" => {
                sessions
                    .update(
                        &format!("session-{}", reviewer.user_id),
                        &json!({"last_activity": "later"}),
                    )
                    .unwrap();
            }
            "revoked-session" => {
                sessions
                    .update(
                        &format!("session-{}", reviewer.user_id),
                        &json!({"active": false}),
                    )
                    .unwrap();
            }
            "revoked-membership" => {
                memberships
                    .update(
                        change,
                        &format!("member-{}", reviewer.user_id),
                        &json!({"status": "revoked"}),
                    )
                    .unwrap();
            }
            "changed-epoch" => {
                accounts
                    .update(&reviewer.user_id, &json!({"session_epoch": "new-epoch"}))
                    .unwrap();
            }
            _ => unreachable!(),
        }
        let current = change == "unrelated-field";
        assert_eq!(
            store
                .store_check_hosted_journal_review(&scope, &guarded)
                .is_ok(),
            current
        );
        let outcome = Records::new(store, JOURNAL_ENTRY).append_protected_journal(
            &scope,
            &json!({
                "id": format!("{change}-journal"), "entry_date": "2026-11-01", "status": "posted",
                "prev_hash": GENESIS_HASH, "entry_hash": "committed-hash",
            }),
            &[json!({"debit": "25"}), json!({"credit": "25"})],
            false,
            &guarded,
        );
        if current {
            outcome.unwrap();
        } else {
            assert!(
                matches!(outcome, Err(StoreError::Forbidden(_))),
                "{outcome:?}"
            );
            assert_eq!(store.store_journal_tip(&scope).unwrap(), GENESIS_HASH);
        }
        let committed = if current { 1 } else { 0 };
        for kind in [
            JOURNAL_ENTRY,
            JOURNAL_SECURITY_EVIDENCE,
            JOURNAL_APPROVAL_CONSUMPTION,
        ] {
            assert_eq!(
                Records::new(store, kind).list(&scope, 10).unwrap().len(),
                committed
            );
        }
        assert_eq!(
            Records::new(store, JOURNAL_LINE)
                .list(&scope, 10)
                .unwrap()
                .len(),
            2 * committed
        );
    }
}

#[test]
fn sqlite_hosted_review_rechecks_reviewer_admission_at_commit() {
    check_hosted_review_revocation(&SqliteGraph::in_memory().unwrap());
}

#[test]
fn postgres_hosted_review_rechecks_reviewer_admission_at_commit() {
    let Some(database) = TestSchema::open("hosted_review_admission") else {
        eprintln!("postgres hosted review test skipped: VIMBAI_TEST_POSTGRES is not set");
        return;
    };
    check_hosted_review_revocation(&PostgresGraph::connect(database.dsn(), 1).unwrap());
}

fn check_protected_period_transitions(store: &impl Graph) {
    use vimbai_common::{clock::unix_microseconds, hash::sha256_hex};
    use vimbai_store::{
        journal_security::{security_authority_head_id, JournalSecurityGuard},
        protected_period::{PeriodChange, PeriodOperation},
        PERIOD_SECURITY_EVIDENCE, SECURITY_AUTHORITY,
    };

    let scope = BookScope::new("controller", "protected-december");
    let now = unix_microseconds().unwrap();
    let expires = now + 120_000_000;
    let envelope = "period-authority-fixture";
    let revision = sha256_hex(b"period-authority-revision");
    Records::new(store, SECURITY_AUTHORITY).initialize_security_authority(
        &scope,
        &json!({
            "id": security_authority_head_id(&scope.book_id), "revision": revision, "envelope": envelope,
        }),
        u64::try_from(expires / 1_000_000).unwrap(),
    ).unwrap();
    let legacy = Records::new(store, CLOSED_PERIOD);
    let close = json!({"period": "2026-11", "closes_on": "2026-12-05", "note": "reviewed"});
    let reopen = json!({
        "period": "2026-11", "reopened_on": "2026-12-05", "reopen_reason": "late adjustment",
    });
    let guard = |operation: PeriodOperation, fields: &Value, key: &str| {
        let command = operation.canonical(fields).unwrap();
        JournalSecurityGuard::from_authorised_command(
            &scope,
            &revision,
            &sha256_hex(envelope.as_bytes()),
            &sha256_hex(&command),
            now,
            expires,
            key,
        )
        .unwrap()
    };
    let close_guard = guard(PeriodOperation::Close, &close, "close-period");
    let reopen_guard = guard(PeriodOperation::Reopen, &reopen, "reopen-period");
    let execute = |operation, fields: &Value, security: &JournalSecurityGuard| {
        store.store_change_protected_period(
            &scope,
            PeriodChange {
                operation,
                fields,
                security,
            },
        )
    };

    assert!(matches!(
        legacy.create(&scope, &close),
        Err(StoreError::Forbidden(_))
    ));
    let closed = execute(PeriodOperation::Close, &close, &close_guard).unwrap();
    assert_eq!(closed["closed_by"], "controller");
    let id = closed["id"].as_str().unwrap();
    assert!(matches!(
        legacy.delete(&scope, id),
        Err(StoreError::Forbidden(_))
    ));
    assert!(matches!(
        legacy.update(&scope, id, &reopen),
        Err(StoreError::Forbidden(_))
    ));
    assert!(matches!(
        execute(PeriodOperation::Reopen, &reopen, &close_guard),
        Err(StoreError::Forbidden(_))
    ));
    let reopened = execute(PeriodOperation::Reopen, &reopen, &reopen_guard).unwrap();
    assert_eq!(reopened["id"], id);
    assert_eq!(reopened["reopened_by"], "controller");
    let replay = execute(PeriodOperation::Close, &close, &close_guard).unwrap();
    assert_eq!(replay, closed);
    assert_eq!(legacy.get(&scope, id).unwrap(), reopened);
    let evidence = Records::new(store, PERIOD_SECURITY_EVIDENCE)
        .list(&scope, 5)
        .unwrap();
    assert_eq!(evidence.len(), 2);
}

#[test]
fn sqlite_protected_period_transitions_are_guarded_and_idempotent() {
    check_protected_period_transitions(&SqliteGraph::in_memory().unwrap());
}

#[test]
fn postgres_protected_period_transitions_are_guarded_and_idempotent() {
    let Some(database) = TestSchema::open("protected_period_transitions") else {
        eprintln!("postgres protected period test skipped: VIMBAI_TEST_POSTGRES is not set");
        return;
    };
    check_protected_period_transitions(&PostgresGraph::connect(database.dsn(), 1).unwrap());
}

fn check_protected_reversal_binding(store: &impl Graph) {
    use vimbai_common::{clock::unix_microseconds, hash::sha256_hex};
    use vimbai_store::{
        journal_reversal::JournalReversalTarget,
        journal_security::{security_authority_head_id, JournalSecurityGuard},
        JOURNAL_SECURITY_EVIDENCE, SECURITY_AUTHORITY,
    };

    let scope = BookScope::new("controller", "reversal-fence");
    let entries = Records::new(store, JOURNAL_ENTRY);
    let original = entries
        .append_journal(
            &scope,
            &json!({
                "id": "protected-reversal-original", "entry_date": "2026-12-01", "status": "posted",
                "prev_hash": GENESIS_HASH, "entry_hash": "original-stamp",
            }),
            &[
                json!({"account_number": "cash", "debit": "13.000001", "credit": "0"}),
                json!({"account_number": "sales", "debit": "0", "credit": "13.000001"}),
            ],
            false,
        )
        .unwrap();
    let now = unix_microseconds().unwrap();
    let deadline = now + 120_000_000;
    let revision = sha256_hex(b"reversal-authority");
    let envelope = "reversal-authority-fixture";
    Records::new(store, SECURITY_AUTHORITY).initialize_security_authority(
        &scope,
        &json!({
            "id": security_authority_head_id(&scope.book_id), "revision": revision, "envelope": envelope,
        }),
        u64::try_from(deadline / 1_000_000).unwrap(),
    ).unwrap();
    let inverse = [
        json!({"account_number": "cash", "debit": "0", "credit": "13.000001"}),
        json!({"account_number": "sales", "debit": "13.000001", "credit": "0"}),
    ];
    let command = json!({"entry_date": "2026-12-05", "lines": inverse});
    let correction = json!({
        "id": "protected-reversal-result", "entry_date": "2026-12-05", "status": "posted",
        "prev_hash": "original-stamp", "entry_hash": "reversal-stamp",
        "reverses_entry_id": "protected-reversal-original",
    });
    let make_guard = |entry: &Value| {
        let target = JournalReversalTarget::from_verified_entry(entry).unwrap();
        let hash = sha256_hex(&target.canonical(&command).unwrap());
        let guard = JournalSecurityGuard::from_authorised_command(
            &scope,
            &revision,
            &sha256_hex(envelope.as_bytes()),
            &hash,
            now,
            deadline,
            "reversal-key",
        )
        .unwrap();
        guard.with_reversal(&scope, target, &command).unwrap()
    };
    let mut stale = original.clone();
    stale["entry_hash"] = json!("incorrect-stamp");
    assert!(matches!(
        entries
            .append_protected_journal(&scope, &correction, &inverse, false, &make_guard(&stale),),
        Err(StoreError::Conflict(_))
    ));
    let guard = make_guard(&original);
    let mut wrong_target = correction.clone();
    wrong_target["reverses_entry_id"] = json!("different-original");
    assert!(matches!(
        entries.append_protected_journal(&scope, &wrong_target, &inverse, false, &guard,),
        Err(StoreError::Forbidden(_))
    ));

    let mut wrong_amount = inverse.clone();
    wrong_amount[0]["credit"] = json!("13.000002");
    wrong_amount[1]["debit"] = json!("13.000002");
    assert!(matches!(
        entries.append_protected_journal(&scope, &correction, &wrong_amount, false, &guard,),
        Err(StoreError::Conflict(_))
    ));
    assert_eq!(store.store_journal_tip(&scope).unwrap(), "original-stamp");
    assert!(Records::new(store, JOURNAL_SECURITY_EVIDENCE)
        .list(&scope, 5)
        .unwrap()
        .is_empty());

    let saved = entries
        .append_protected_journal(&scope, &correction, &inverse, false, &guard)
        .unwrap();
    let recovered = store
        .store_recover_protected_journal(&scope, &guard)
        .unwrap()
        .unwrap();
    assert_eq!(saved["id"], recovered["id"]);
    assert_eq!(recovered["reverses_entry_id"], original["id"]);
    let audit = Records::new(store, JOURNAL_SECURITY_EVIDENCE)
        .list(&scope, 5)
        .unwrap();
    assert_eq!(audit.len(), 1);
    assert_eq!(audit[0]["reverses_entry_hash"], original["entry_hash"]);
}

#[test]
fn sqlite_protected_reversal_binds_the_original_and_exact_amounts() {
    check_protected_reversal_binding(&SqliteGraph::in_memory().unwrap());
}

#[test]
fn postgres_protected_reversal_binds_the_original_and_exact_amounts() {
    let Some(database) = TestSchema::open("protected_reversal_binding") else {
        eprintln!("postgres protected reversal test skipped: VIMBAI_TEST_POSTGRES is not set");
        return;
    };
    check_protected_reversal_binding(&PostgresGraph::connect(database.dsn(), 1).unwrap());
}

fn check_offline_staging(store: &impl Graph) {
    use vimbai_common::{clock::unix_microseconds, hash::sha256_hex};
    use vimbai_store::{
        journal_admission::JournalRecordFence,
        journal_security::{security_authority_head_id, JournalSecurityGuard},
        offline_journal::{OfflineOutbox, OfflineStage},
        replica_receipt::ReceiptApplication,
        shared::SharedRecords,
        RecordKind, OFFLINE_JOURNAL_CLOCK, OFFLINE_JOURNAL_HEAD, OFFLINE_JOURNAL_PENDING,
        OFFLINE_REPLICA_RECEIPT, SECURITY_AUTHORITY,
    };
    let scope = BookScope::new("offline-clerk", "offline-shared-book");
    let now = unix_microseconds().unwrap();
    let expiry = now + 120_000_000;
    let revision = sha256_hex(b"offline-authority");
    let envelope = "offline-authority-fixture";
    Records::new(store, SECURITY_AUTHORITY).initialize_security_authority(
        &scope, &json!({
            "id": security_authority_head_id(&scope.book_id), "revision": revision, "envelope": envelope,
        }), u64::try_from(expiry / 1_000_000).unwrap(),
    ).unwrap();
    let lease = sha256_hex(b"lease");
    let first = sha256_hex(b"first");
    let second = sha256_hex(b"second");
    let fork = sha256_hex(b"fork");
    let guard = |submission: &str| {
        JournalSecurityGuard::from_authorised_command(
            &scope,
            &revision,
            &sha256_hex(envelope.as_bytes()),
            &sha256_hex(submission.as_bytes()),
            now,
            expiry,
            submission,
        )
        .unwrap()
    };
    let kind = RecordKind::new("SyncDevice", "OWNS_SYNC_DEVICE");
    let devices = SharedRecords::new(store, kind);
    let device = devices
        .create(
            &scope.book_id,
            &json!({
                "id": "phone", "device_id": "phone", "member_user_id": scope.user_id,
            }),
        )
        .unwrap();
    let fence = JournalRecordFence::from_book(
        kind,
        &scope.book_id,
        &device,
        &["member_user_id", "device_id", "active", "revoked_at"],
    )
    .unwrap();
    let stage = |sequence, digest: &str, previous, bound, sealed: &str| {
        store.store_stage_offline_journal(
            &scope,
            OfflineStage {
                lease: &lease,
                device: "phone",
                sequence,
                submission: digest,
                expected_head: previous,
                clock_lower_bound: bound,
                device_fence: Some(&fence),
                sealed_record: sealed,
            },
            &guard(digest),
        )
    };
    let initial = stage(1, &first, None, 100, "initial-sealed-ciphertext").unwrap();
    assert!(!initial.replayed);
    let retry = stage(1, &first, None, 101, "new-ciphertext-for-exact-retry").unwrap();
    assert!(retry.replayed);
    assert_eq!(retry.id, initial.id);
    let pending = Records::new(store, OFFLINE_JOURNAL_PENDING);
    assert_eq!(
        pending.get(&scope, &initial.id).unwrap()["sealed"],
        "initial-sealed-ciphertext"
    );
    assert!(matches!(
        stage(1, &fork, None, 101, "fork-ciphertext"),
        Err(StoreError::Conflict(_))
    ));
    assert!(matches!(
        stage(
            2,
            &second,
            Some((1, first.as_str())),
            100,
            "candidate-ciphertext"
        ),
        Err(StoreError::Conflict(_))
    ));
    assert_eq!(pending.list(&scope, 10).unwrap().len(), 1);
    assert_eq!(
        Records::new(store, OFFLINE_JOURNAL_HEAD)
            .list(&scope, 5)
            .unwrap()[0]["sequence"],
        1
    );
    assert_eq!(
        Records::new(store, OFFLINE_JOURNAL_CLOCK)
            .list(&scope, 5)
            .unwrap()[0]["lower_bound"],
        101
    );
    assert!(stage(
        2,
        &second,
        Some((1, first.as_str())),
        102,
        "candidate-ciphertext"
    )
    .is_ok());
    let outbox = |lease_digest, bound| {
        let query = OfflineOutbox {
            device: "phone",
            lease_digest,
            device_fence: &fence,
            clock_lower_bound: bound,
        };
        let command = sha256_hex(&query.command());
        let security = JournalSecurityGuard::from_authorised_command(
            &scope,
            &revision,
            &sha256_hex(envelope.as_bytes()),
            &command,
            now,
            expiry,
            "read outbox",
        )
        .unwrap();
        store.store_next_offline_submission(&scope, query, &security)
    };
    assert!(matches!(
        outbox(Some(lease.as_str()), 101),
        Err(StoreError::Conflict(_))
    ));
    assert_eq!(
        outbox(Some(lease.as_str()), 102).unwrap().unwrap()["id"],
        initial.id
    );
    assert!(outbox(Some("another-stream"), 102).unwrap().is_none());
    let received = sha256_hex(b"receipt payload");
    let authoritative_id =
        vimbai_store::offline_confirmation::receipt_id(&scope, "phone", &lease, 1);
    let sealed_digest = sha256_hex(b"initial-sealed-ciphertext");
    let receipt_guard = guard(&received);
    let apply = |submission: &str, bound| {
        store.store_apply_offline_receipt(
            &scope,
            ReceiptApplication {
                pending_id: &initial.id,
                lease_digest: &lease,
                sequence: 1,
                submission_digest: submission,
                authority_receipt_id: &authoritative_id,
                journal_id: "confirmed-journal",
                journal_hash: "verified-hash",
                sealed_digest: &sealed_digest,
                payload_digest: &received,
                clock_lower_bound: bound,
                signed_receipt: "verified fixture receipt",
                device: &fence,
            },
            &receipt_guard,
        )
    };
    assert!(matches!(apply(&fork, 103), Err(StoreError::Conflict(_))));
    assert!(matches!(apply(&first, 101), Err(StoreError::Conflict(_))));
    assert!(Records::new(store, OFFLINE_REPLICA_RECEIPT)
        .list(&scope, 5)
        .unwrap()
        .is_empty());
    assert_eq!(
        pending.get(&scope, &initial.id).unwrap()["status"],
        "provisional"
    );
    let applied = apply(&first, 103).unwrap();
    assert!(!applied.replayed);
    let replay = apply(&first, 103).unwrap();
    assert!(replay.replayed);
    assert_eq!(replay.id, applied.id);
    assert_eq!(
        pending.get(&scope, &initial.id).unwrap()["status"],
        "confirmed"
    );
    assert_eq!(
        Records::new(store, OFFLINE_REPLICA_RECEIPT)
            .list(&scope, 5)
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        outbox(Some(lease.as_str()), 103).unwrap().unwrap()["sequence"],
        2
    );
    // Trust fields cannot be changed through the ordinary sync record path.
    assert!(matches!(
        devices.update(&scope.book_id, "phone", &json!({"active": false})),
        Err(StoreError::Forbidden(_))
    ));
    use vimbai_store::{
        device_quarantine::{canonical, DeviceQuarantine, DeviceQuarantineReason},
        journal_admission::JournalAdmissionFence,
        PlatformRecords, AUTHENTICATED_SESSION,
    };
    let account_kind = vimbai_store::PERSON;
    let book_kind = RecordKind::new("SyncBook", "OWNS_SYNC_BOOK");
    let membership_kind = RecordKind::new("SyncMembership", "OWNS_SYNC_MEMBERSHIP");
    let account = PlatformRecords::new(store, account_kind)
        .create(&json!({
            "id": scope.user_id, "status": "active", "session_epoch": "verified-epoch",
        }))
        .unwrap();
    let session = PlatformRecords::new(store, AUTHENTICATED_SESSION)
        .create(&json!({
            "id": "offline-clerk-session", "active": true, "actor_id": scope.user_id,
            "credential_epoch": "verified-epoch", "expires_at": expiry / 1_000_000,
        }))
        .unwrap();
    let book = SharedRecords::new(store, book_kind)
        .create(&scope.book_id, &json!({"id": scope.book_id}))
        .unwrap();
    let membership = SharedRecords::new(store, membership_kind)
        .create(
            &scope.book_id,
            &json!({
                "id": "offline-clerk-member", "member_user_id": scope.user_id,
                "status": "active", "role": "owner",
            }),
        )
        .unwrap();
    let admission = JournalAdmissionFence::from_verified_evidence(
        &scope,
        [
            JournalRecordFence::from_platform(account_kind, &account, &["status", "session_epoch"])
                .unwrap(),
            JournalRecordFence::from_platform(
                AUTHENTICATED_SESSION,
                &session,
                &["active", "actor_id", "credential_epoch", "expires_at"],
            )
            .unwrap(),
        ],
        [
            JournalRecordFence::from_book(book_kind, &scope.book_id, &book, &["organisation_id"])
                .unwrap(),
            JournalRecordFence::from_book(
                membership_kind,
                &scope.book_id,
                &membership,
                &["member_user_id", "role", "status"],
            )
            .unwrap(),
        ],
    )
    .unwrap();
    let reason = DeviceQuarantineReason::Compromised;
    let quarantine = JournalSecurityGuard::from_authorised_command(
        &scope,
        &revision,
        &sha256_hex(envelope.as_bytes()),
        &sha256_hex(&canonical("phone", None, reason)),
        now,
        expiry,
        "quarantine fixture",
    )
    .unwrap()
    .with_admission(&scope, &admission)
    .unwrap();
    let result = store
        .store_quarantine_device(
            &scope,
            DeviceQuarantine {
                device_id: "phone",
                replacement_device_id: None,
                reason,
                security: &quarantine,
            },
        )
        .unwrap();
    assert_eq!(result["status"], "quarantined");
    assert!(matches!(
        stage(3, &fork, Some((2, second.as_str())), 103, "revoked"),
        Err(StoreError::Forbidden(_))
    ));
    assert_eq!(pending.list(&scope, 10).unwrap().len(), 2);
    assert_eq!(store.store_journal_tip(&scope).unwrap(), GENESIS_HASH);
}

#[test]
fn sqlite_offline_staging_retries_without_duplicate_records() {
    check_offline_staging(&SqliteGraph::in_memory().unwrap());
}

#[test]
fn postgres_offline_staging_retries_without_duplicate_records() {
    let Some(database) = TestSchema::open("offline_staging_checkpoints") else {
        eprintln!("postgres offline staging test skipped: VIMBAI_TEST_POSTGRES is not set");
        return;
    };
    check_offline_staging(&PostgresGraph::connect(database.dsn(), 1).unwrap());
}

#[test]
fn sqlite_automatic_retry_cannot_overwrite_concurrent_reopening() {
    let dir = tempfile::tempdir().expect("temporary store directory");
    let path = dir.path().join("reopen.sqlite");
    let left = SqliteGraph::open(&path).expect("the clock's handle");
    let right = SqliteGraph::open(&path).expect("the person's handle");
    check_stale_close_after_reopening(&left, &right);
}

#[test]
fn postgres_automatic_retry_cannot_overwrite_concurrent_reopening() {
    let Some(database) = TestSchema::open("vimbai_reopen_race") else {
        eprintln!("postgres reopen race: skipped, VIMBAI_TEST_POSTGRES is not set");
        return;
    };
    let left = PostgresGraph::connect(database.dsn(), 1).expect("the clock's handle");
    let right = PostgresGraph::connect(database.dsn(), 1).expect("the person's handle");
    check_stale_close_after_reopening(&left, &right);
}

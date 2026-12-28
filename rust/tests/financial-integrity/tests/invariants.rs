//! The five invariants ledger-core owns, proven from outside ledger-core.
//!
//! Nothing here reaches into the kernel's internals: every one of these walks the public surface a domain calls. That is
//! the point of the crate - if a rule stops holding, the test that names it fails, and the failure is not in the same
//! file as the code it accuses.
//!
//! 1. `an_entry_balances_or_is_refused` - debits equal credits, or the entry does not exist
//! 2. `a_posted_entry_cannot_be_edited_or_deleted` - a correction is a reversing entry, not an edit
//! 3. `a_reversal_that_is_not_the_mirror_is_refused` and `a_reversal_nets_the_original_to_zero`
//! 4. `the_hash_chain_breaks_when_a_posted_line_is_altered` - tamper evidence, not tamper prevention dressed up
//! 5. `an_exact_comparison_refuses_a_difference_a_float_would_swallow` - no float enters the comparison path

use serde_json::{json, Value};
use vimbai_common::Money;
use vimbai_ledger_core::double_entry::ValidationReport;
use vimbai_ledger_core::reversal::{flatten_lines, AccountMovement};
use vimbai_ledger_core::{
    chain_state_from_digests, check_reversal, compute_entry_hash, validate_lines,
    validate_money_lines, EntryDigest, JournalLine,
};
use vimbai_service_accounting::ledger_book;
use vimbai_store::fake::MemoryGraph;
use vimbai_store::{BookScope, Records};

fn scope() -> BookScope {
    BookScope::new("user-1", "book-1")
}

fn line(account: &str, debit: &str, credit: &str) -> Value {
    json!({ "account_number": account, "debit": debit, "credit": credit })
}

fn entry(status: &str, lines: Value) -> Value {
    json!({ "entry_date": "2026-03-15", "description": "a sale", "status": status, "lines": lines })
}

/// A Book with a small chart, because an entry may only move accounts its own Book owns.
fn charted() -> MemoryGraph {
    let graph = MemoryGraph::new();
    for (number, kind, normal) in [
        ("1000", "asset", "debit"),
        ("4000", "revenue", "credit"),
        ("5000", "expense", "debit"),
    ] {
        Records::new(&graph, vimbai_store::LEDGER_ACCOUNT)
            .create(
                &scope(),
                &json!({ "account_number": number, "name": format!("{kind} {number}"),
                         "account_type": kind, "normal_balance": normal }),
            )
            .expect("an account");
    }
    graph
}

fn m(text: &str) -> Money {
    Money::parse(text).expect("an amount")
}

fn valid(report: &ValidationReport) -> bool {
    report.valid
}

#[test]
fn an_entry_balances_or_is_refused() {
    // two lines that agree
    let balanced = validate_lines(&[
        JournalLine::new(m("250.0"), m("0.0")),
        JournalLine::new(m("0.0"), m("250.0")),
    ]);
    assert!(valid(&balanced), "{balanced:?}");

    // two that do not: 250 in, 240 out
    let unbalanced = validate_lines(&[
        JournalLine::new(m("250.0"), m("0.0")),
        JournalLine::new(m("0.0"), m("240.0")),
    ]);
    assert!(!valid(&unbalanced), "a difference must be refused");
    assert!(!unbalanced.errors.is_empty());

    // a line that moves money both ways at once, and a line that moves none
    let both_ways = validate_lines(&[
        JournalLine::new(m("10.0"), m("10.0")),
        JournalLine::new(m("10.0"), m("10.0")),
    ]);
    assert!(!valid(&both_ways), "a line cannot be a debit and a credit");
    let empty = validate_lines(&[
        JournalLine::new(m("0.0"), m("0.0")),
        JournalLine::new(m("0.0"), m("0.0")),
    ]);
    assert!(!valid(&empty), "a line must move something");

    // and the domain above the kernel refuses the same entry before it is ever stamped
    let graph = charted();
    let refused = ledger_book::create_entry(
        &graph,
        &scope(),
        &entry(
            "posted",
            json!([line("1000", "250.00", "0"), line("4000", "0", "240.00")]),
        ),
    );
    assert!(refused.is_err(), "a Book must not hold an unbalanced entry");
    // ... so nothing was written
    assert!(
        graph.held("book-1", "JournalEntry").is_empty(),
        "nothing was written"
    );
}

#[test]
fn a_balanced_journal_that_cannot_survive_wire_encoding_is_refused_without_writes() {
    let graph = charted();
    let lines = json!([
        line("1000", "0.0000006", "0"),
        line("5000", "0.0000006", "0"),
        line("4000", "0", "0.0000012")
    ]);
    for status in ["draft", "posted"] {
        let error = ledger_book::create_entry(&graph, &scope(), &entry(status, lines.clone()))
            .expect_err("rounding the lines independently would store an imbalance");
        assert!(
            error.to_string().contains("supported decimal places"),
            "{error}"
        );
    }
    for family in [
        "JournalEntry",
        "JournalDraft",
        "JournalLine",
        "JournalDraftLine",
    ] {
        assert!(
            graph.held("book-1", family).is_empty(),
            "unexpected {family} write"
        );
    }
}

#[test]
fn lossless_journal_amounts_survive_the_store_and_hash_chain() {
    let graph = charted();
    let lines = json!([
        {"account_number": "1000", "debit": 9007199254740993_u64},
        line("5000", "0.0000010000", "0"),
        line("4000", "0", "9007199254740993.000001")
    ]);
    let posted = ledger_book::create_entry(&graph, &scope(), &entry("posted", lines))
        .expect("a large integer token and a decimal string keep their exact values");
    assert_eq!(posted["lines"][0]["debit"], "9007199254740993.000000");
    assert_eq!(posted["lines"][1]["debit"], "0.000001");
    assert_eq!(posted["lines"][2]["credit"], "9007199254740993.000001");

    let held = graph.held("book-1", "JournalLine");
    assert_eq!(held.len(), 3);
    assert!(held
        .iter()
        .any(|line| line["credit"] == "9007199254740993.000001"));
    let chain = ledger_book::verify_chain(&graph, &scope()).expect("chain report");
    assert_eq!(chain["valid"], true, "{chain}");
}

#[test]
fn a_posted_entry_cannot_be_edited_or_deleted() {
    let graph = charted();
    let posted = ledger_book::create_entry(
        &graph,
        &scope(),
        &entry(
            "posted",
            json!([line("1000", "250.00", "0"), line("4000", "0", "250.00")]),
        ),
    )
    .expect("a balanced entry is accepted");
    let id = posted["id"].as_str().expect("an id").to_string();

    // editing it is refused, whichever stamped field is touched
    let edited = ledger_book::update_entry(
        &graph,
        &scope(),
        &id,
        &json!({ "description": "something else" }),
    );
    assert!(
        edited.is_err(),
        "a posted entry is not editable: {edited:?}"
    );

    // deleting it is refused
    let deleted = ledger_book::delete_entry(&graph, &scope(), &id);
    assert!(
        deleted.is_err(),
        "a posted entry is not deletable: {deleted:?}"
    );

    // and it is still exactly what it was
    let still = ledger_book::get_entry(&graph, &scope(), &id).expect("still there");
    assert_eq!(still["status"], json!("posted"));
    assert_eq!(still["description"], json!("a sale"));

    // a draft, on the other hand, is the working copy the rule is protecting: it may go
    let draft = ledger_book::create_entry(
        &graph,
        &scope(),
        &entry(
            "draft",
            json!([line("5000", "10.00", "0"), line("1000", "0", "10.00")]),
        ),
    )
    .expect("a draft");
    let draft_id = draft["id"].as_str().expect("an id").to_string();
    ledger_book::delete_entry(&graph, &scope(), &draft_id).expect("a draft may be discarded");
}

fn movements(account: &str, amount: &str, debit: bool) -> AccountMovement {
    AccountMovement {
        account: account.to_string(),
        debit: if debit { m(amount) } else { Money::zero() },
        credit: if debit { Money::zero() } else { m(amount) },
    }
}

#[test]
fn a_reversal_that_is_not_the_mirror_is_refused() {
    let original = vec![
        movements("1000", "250.0", true),
        movements("4000", "250.0", false),
    ];

    // the mirror: same accounts, sides swapped
    let mirrored = vec![
        movements("1000", "250.0", false),
        movements("4000", "250.0", true),
    ];
    let accepted = check_reversal(&original, &mirrored);
    assert!(accepted.valid, "{accepted:?}");

    // a different amount is not a reversal, it is a second entry wearing the same accounts
    let wrong_amount = vec![
        movements("1000", "240.0", false),
        movements("4000", "240.0", true),
    ];
    assert!(!check_reversal(&original, &wrong_amount).valid);

    // an account the original did not touch is not a reversal either
    let extra_account = vec![
        movements("1000", "250.0", false),
        movements("4000", "250.0", true),
        movements("5000", "1.0", true),
    ];
    assert!(!check_reversal(&original, &extra_account).valid);

    // a partial mirror - one account flipped, one not - is the tempting one, and it is refused
    let half = vec![
        movements("1000", "250.0", false),
        movements("4000", "250.0", false),
    ];
    assert!(!check_reversal(&original, &half).valid);
}

#[test]
fn a_reversal_nets_the_original_to_zero() {
    let accounts = ["1000".to_string(), "4000".to_string(), "5000".to_string()];
    // an entry moving three accounts: 250 out of the bank, 150 of it revenue and 100 of it an expense correction
    let original = vec![
        movements("1000", "250.0", true),
        movements("4000", "150.0", false),
        movements("5000", "100.0", false),
    ];
    let reversal: Vec<AccountMovement> = original
        .iter()
        .map(|move_| AccountMovement {
            account: move_.account.clone(),
            debit: move_.credit.clone(),
            credit: move_.debit.clone(),
        })
        .collect();
    // flattening a written entry and its mirror must give the same shape back
    let written = vec![
        JournalLine::new(m("250.0"), m("0.0")),
        JournalLine::new(m("0.0"), m("150.0")),
        JournalLine::new(m("0.0"), m("100.0")),
    ];
    assert_eq!(flatten_lines(&written, &accounts), original);

    assert!(check_reversal(&original, &reversal).valid);

    // every account the pair touched ends at exactly zero, not at "close enough to zero"
    for account in &accounts {
        let net: Money = original
            .iter()
            .chain(reversal.iter())
            .filter(|move_| &move_.account == account)
            .fold(Money::zero(), |running, move_| {
                running.plus(&move_.debit).minus(&move_.credit)
            });
        assert_eq!(net, Money::zero(), "account {account} nets to {net}");
    }
}

#[test]
fn the_hash_chain_breaks_when_a_posted_line_is_altered() {
    // three entries, each stamped over the one before it, exactly as the ledger writer records them
    fn ledger_payload(description: &str, amount: &str) -> Value {
        json!({ "entry_date": "2026-03-15", "description": description,
                "lines": [json!({"account_number": "1000", "debit": amount, "credit": "0"}),
                          json!({"account_number": "4000", "debit": "0", "credit": amount})] })
    }
    fn digest(id: &str, payload: Value, prev: &str) -> EntryDigest {
        let stamp = compute_entry_hash(prev, &payload).expect("a stamp");
        EntryDigest {
            entry_id: id.to_string(),
            payload: payload.as_object().expect("an object").clone(),
            prev_hash: prev.to_string(),
            stored_hash: Some(stamp),
        }
    }

    let genesis = vimbai_ledger_core::GENESIS_HASH.to_string();
    let first = digest("entry-1", ledger_payload("first", "250.00"), &genesis);
    let second = digest(
        "entry-2",
        ledger_payload("second", "100.00"),
        &first.stored_hash.clone().unwrap(),
    );
    let third = digest(
        "entry-3",
        ledger_payload("third", "50.00"),
        &second.stored_hash.clone().unwrap(),
    );
    let chain = vec![first.clone(), second.clone(), third];

    let intact = chain_state_from_digests(&chain);
    assert!(intact.valid, "an untouched chain must verify: {intact:?}");
    assert_eq!(intact.entries_checked, 3);

    // somebody edits the middle entry's amount and leaves the stamp it was recorded with
    let mut tampered = second.clone();
    tampered.payload = ledger_payload("second", "900.00")
        .as_object()
        .expect("an object")
        .clone();
    let detected = chain_state_from_digests(&[first.clone(), tampered.clone(), chain[2].clone()]);
    assert!(
        !detected.valid,
        "an altered line must fail its own stamp: {detected:?}"
    );
    assert!(
        detected
            .errors
            .iter()
            .any(|error| format!("{error:?}").contains("entry-2")),
        "the break must name the entry: {detected:?}"
    );

    // and re-stamping the edited entry breaks the entry after it, because that one chained over the old stamp
    let mut restamped = tampered;
    restamped.stored_hash = Some(
        compute_entry_hash(
            &first.stored_hash.clone().unwrap(),
            &Value::Object(restamped.payload.clone()),
        )
        .expect("a stamp"),
    );
    let relinked = chain_state_from_digests(&[first.clone(), restamped.clone(), chain[2].clone()]);
    assert!(
        !relinked.valid,
        "the next entry still names the old stamp: {relinked:?}"
    );

    // a wholly re-stamped chain verifies again - the guarantee is tamper evidence, not tamper prevention, and this is
    // what it means: changing history is detectable unless every later stamp is recomputed too
    let repaired_second_stamp = restamped.stored_hash.clone().unwrap();
    let repaired_third = digest(
        "entry-3",
        ledger_payload("third", "50.00"),
        &repaired_second_stamp,
    );
    let repaired = chain_state_from_digests(&[first, restamped, repaired_third]);
    assert!(
        repaired.valid,
        "a chain rebuilt end to end verifies: {repaired:?}"
    );
}

#[test]
fn an_exact_comparison_refuses_a_difference_a_float_would_swallow() {
    // 0.1 + 0.2 against 0.3 is the classic trap: in binary fractions the two do not add up to the third
    let exact = validate_money_lines(&[
        (Money::parse("0.1").expect("an amount"), Money::zero()),
        (Money::parse("0.2").expect("an amount"), Money::zero()),
        (Money::zero(), Money::parse("0.3").expect("an amount")),
    ]);
    assert!(valid(&exact), "{exact:?}");

    // and a difference of one unit in the thirtieth decimal place is refused, where a float comparison would have
    // called the two sides equal and posted an entry that does not balance
    let off_by_a_whisker = validate_money_lines(&[
        (
            Money::parse("0.300000000000000000000000000001").expect("an amount"),
            Money::zero(),
        ),
        (Money::zero(), Money::parse("0.3").expect("an amount")),
    ]);
    assert!(
        !valid(&off_by_a_whisker),
        "an exact comparison must refuse a one-digit difference: {off_by_a_whisker:?}"
    );

    // the check is not brute force: an amount far beyond f64's 15 digits balances exactly
    let large = "123456789012345678901234567890.123456789";
    let mirror = validate_money_lines(&[
        (Money::parse(large).expect("an amount"), Money::zero()),
        (Money::zero(), Money::parse(large).expect("an amount")),
    ]);
    assert!(valid(&mirror), "{mirror:?}");
}

#[test]
fn every_kernel_crate_forbids_unsafe_code() {
    // the promise is the attribute, not a sentence in a comment: this fails the day somebody deletes it
    let kernel = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/kernel");
    let mut checked = 0;
    for crate_dir in std::fs::read_dir(&kernel).expect("the kernel") {
        let crate_dir = crate_dir.expect("an entry").path();
        let lib = crate_dir.join("src/lib.rs");
        if !lib.exists() {
            continue;
        }
        let source = std::fs::read_to_string(&lib).expect("lib.rs");
        assert!(
            source.contains("#![forbid(unsafe_code)]"),
            "{} must forbid unsafe code",
            lib.display()
        );
        assert!(
            !source.contains("unsafe {") && !source.contains("unsafe fn"),
            "{} must contain no unsafe block",
            lib.display()
        );
        checked += 1;
    }
    assert!(checked >= 2, "the kernel is more than one crate: {checked}");
}

#[test]
fn a_regular_post_cannot_claim_to_reverse_an_original() {
    let graph = charted();
    let book = scope();
    let posting = entry(
        "posted",
        json!([line("1000", "25", "0"), line("4000", "0", "25")]),
    );
    let original = ledger_book::create_entry(&graph, &book, &posting).expect("original");
    let original_id = original["id"].as_str().expect("original ID");

    let mut impersonation = posting;
    impersonation["reverses_entry_id"] = json!(original_id);
    let refusal =
        ledger_book::create_entry(&graph, &book, &impersonation).expect_err("forged reversal");
    assert!(refusal.to_string().contains("journal reversal command"));
    assert_eq!(
        Records::new(&graph, vimbai_store::JOURNAL_ENTRY)
            .list(&book, 10)
            .unwrap()
            .len(),
        1
    );

    let reversal = ledger_book::reverse_entry(&graph, &book, original_id, None)
        .expect("authorised command path");
    assert_eq!(reversal["reverses_entry_id"], original_id);
}

#[test]
fn posting_and_verification_follow_links_despite_clock_skew() {
    let graph = vimbai_store::sqlite::SqliteGraph::in_memory().expect("in-memory SQLite");
    let book = scope();
    for number in ["1000", "4000"] {
        Records::new(&graph, vimbai_store::LEDGER_ACCOUNT)
            .create(&book, &json!({"account_number": number}))
            .expect("account");
    }
    let mut payload = entry(
        "posted",
        json!([line("1000", "25", "0"), line("4000", "0", "25")]),
    );
    let mut prev = json!(vimbai_ledger_core::hash_chain::GENESIS_HASH);
    for recorded_at in ["2026-11-03", "2026-11-02", "2026-11-04"] {
        payload["created_at"] = json!(recorded_at);
        let posted = ledger_book::create_entry(&graph, &book, &payload).expect("posted");
        assert_eq!(posted["prev_hash"], prev);
        prev = posted["entry_hash"].clone();
    }
    let report = ledger_book::verify_chain(&graph, &book).expect("chain");
    assert_eq!(report["valid"], true, "{report}");
    assert_eq!(report["entries_checked"], 3);
    assert_eq!(report["head_hash"], prev);
}

#[test]
fn a_sqlite_draft_posts_at_the_same_address_and_is_consumed() {
    let graph = vimbai_store::sqlite::SqliteGraph::in_memory().expect("in-memory SQLite");
    let book = scope();
    for number in ["1000", "4000"] {
        Records::new(&graph, vimbai_store::LEDGER_ACCOUNT)
            .create(&book, &json!({"account_number": number}))
            .expect("account");
    }
    let draft = ledger_book::create_entry(
        &graph,
        &book,
        &entry(
            "draft",
            json!([line("1000", "25", "0"), line("4000", "0", "25")]),
        ),
    )
    .expect("save draft");
    let id = draft["id"].as_str().unwrap();

    let posted = ledger_book::post_draft(&graph, &book, id).expect("post it once");
    assert_eq!(posted["id"], id);
    assert_eq!(posted["status"], "posted");
    assert!(ledger_book::post_draft(&graph, &book, id).is_err());
    assert!(Records::new(&graph, vimbai_store::JOURNAL_DRAFT_LINE)
        .list(&book, 10)
        .unwrap()
        .is_empty());
    let report = ledger_book::verify_chain(&graph, &book).unwrap();
    assert_eq!(report["valid"], true, "{report}");
    assert_eq!(report["entries_checked"], 1);
}

fn exercise_atomic_expense(store: &(impl vimbai_store::Graph + Sync)) {
    use vimbai_service_accounting::{cashbook, chart, expenses};
    use vimbai_store::{
        StoreError, CASH_BANK_ACCOUNT, CASH_ENTRY, EXPENSES_JOURNAL, JOURNAL_ENTRY,
        STANDARDS_CONFIG,
    };

    let scope = BookScope::new("expense-writer", "expense-book");
    chart::seed_opening_chart(store, &scope, "business").unwrap();
    Records::new(store, STANDARDS_CONFIG)
        .create(&scope, &json!({"reporting_currency": "ZWL"}))
        .unwrap();
    let bank = cashbook::create_account(
        store,
        &scope,
        &json!({
            "account_code": "BANK-1", "account_name": "Bank", "account_type": "bank",
            "opening_balance": "5000.00",
        }),
    )
    .unwrap();
    let mut request = json!({
        "entry_date": "2026-11-24", "reference_number": "EXP-ATOMIC", "total_amount": "100.00",
        "expense_account": "6300", "money_account": "1010", "paid_from": "missing",
        "currency": "USD", "exchange_rate": "25.50005",
    });
    assert!(expenses::create_expense(store, &scope, &request).is_err());
    for kind in [JOURNAL_ENTRY, CASH_ENTRY, EXPENSES_JOURNAL] {
        assert!(Records::new(store, kind)
            .list(&scope, 10)
            .unwrap()
            .is_empty());
    }
    request["paid_from"] = json!("BANK-1");

    let barrier = std::sync::Barrier::new(2);
    let call = || {
        barrier.wait();
        expenses::create_expense(store, &scope, &request)
    };
    let (first, second) = std::thread::scope(|threads| {
        let one = threads.spawn(call);
        let other = threads.spawn(call);
        (one.join().unwrap().unwrap(), other.join().unwrap().unwrap())
    });
    assert_eq!(first, second);
    let cash = Records::new(store, CASH_ENTRY)
        .get(&scope, first["cash_entry_id"].as_str().unwrap())
        .unwrap();
    assert_eq!(cash["base_amount"], first["total_amount"]);
    assert_eq!(cash["journal_entry_id"], first["journal_entry_id"]);
    assert_eq!(cash["amount"], "100.000000");
    assert_eq!(cash["currency"], "USD");
    let account = Records::new(store, CASH_BANK_ACCOUNT)
        .get(&scope, bank["id"].as_str().unwrap())
        .unwrap();
    assert_eq!(account["current_balance"], "2450.000000");
    for kind in [JOURNAL_ENTRY, CASH_ENTRY, EXPENSES_JOURNAL] {
        assert_eq!(Records::new(store, kind).list(&scope, 10).unwrap().len(), 1);
    }

    request["total_amount"] = json!("101.00");
    assert!(matches!(
        expenses::create_expense(store, &scope, &request),
        Err(StoreError::Conflict(_))
    ));
    request["reference_number"] = json!("EXP-UNPAID");
    request["paid_from"] = Value::Null;
    let unpaid = expenses::create_expense(store, &scope, &request).unwrap();
    assert!(unpaid["cash_entry_id"].is_null());
    assert_eq!(
        Records::new(store, CASH_ENTRY)
            .list(&scope, 10)
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        ledger_book::verify_chain(store, &scope).unwrap()["valid"],
        true
    );
}

#[test]
fn sqlite_paid_expense_replays_the_single_committed_effect() {
    let store = vimbai_store::sqlite::SqliteGraph::in_memory().unwrap();
    exercise_atomic_expense(&store);
}

#[test]
fn postgres_paid_expense_replays_the_single_committed_effect() {
    let Some(database) = vimbai_test_support::TestSchema::open("expense_atomic") else {
        eprintln!("postgres expense test skipped: VIMBAI_TEST_POSTGRES is not set");
        return;
    };
    let store = vimbai_store::postgres::PostgresGraph::connect(database.dsn(), 4).unwrap();
    exercise_atomic_expense(&store);
}

fn exercise_atomic_opening(store: &(impl vimbai_store::Graph + Sync)) {
    use vimbai_service_accounting::{chart, opening_balances};
    use vimbai_store::{StoreError, JOURNAL_ENTRY, OPENING_BALANCE};

    let scope = BookScope::new("opening-writer", "opening-book");
    chart::seed_opening_chart(store, &scope, "business").unwrap();
    let request = json!({
        "entry_date": "2026-01-01", "notes": "Opening statement",
        "lines": [
            {"account_number": "1010", "debit": "50.0"},
            {"account_number": "3000", "credit": "50.00"},
        ],
    });
    for invalid in [
        json!({"entry_date": "2026-02-30", "lines": request["lines"]}),
        json!({"entry_date": "2026-01-01", "lines": [
            {"account_number": "1010", "debit": "50"},
            {"account_number": "4000", "credit": "50"},
        ]}),
        json!({"entry_date": "2026-01-01", "lines": [
            {"account_number": "1010", "debit": "50.0000001"},
            {"account_number": "3000", "credit": "50.0000001"},
        ]}),
    ] {
        assert!(opening_balances::post_opening_balances(store, &scope, &invalid).is_err());
    }
    assert!(Records::new(store, JOURNAL_ENTRY)
        .list(&scope, 10)
        .unwrap()
        .is_empty());
    let mut reordered = request.clone();
    reordered["lines"].as_array_mut().unwrap().reverse();
    reordered["lines"][0]["credit"] = json!("50");
    reordered["created_at"] = json!("2026-01-02T00:00:00Z");

    let start = std::sync::Barrier::new(2);
    let (first, second) = std::thread::scope(|threads| {
        let one = threads.spawn(|| {
            start.wait();
            opening_balances::post_opening_balances(store, &scope, &request)
        });
        let two = threads.spawn(|| {
            start.wait();
            opening_balances::post_opening_balances(store, &scope, &reordered)
        });
        (one.join().unwrap().unwrap(), two.join().unwrap().unwrap())
    });
    assert_eq!(first, second);
    assert_eq!(
        opening_balances::opening_balances(store, &scope).unwrap(),
        first
    );
    assert_eq!(
        ledger_book::verify_chain(store, &scope).unwrap()["entries_checked"],
        1
    );
    assert!(first.get("request_fingerprint").is_none());

    let mut different = request.clone();
    different["entry_date"] = json!("2026-01-02");
    assert!(matches!(
        opening_balances::post_opening_balances(store, &scope, &different),
        Err(StoreError::Conflict(_))
    ));

    let receipts = Records::new(store, OPENING_BALANCE);
    receipts
        .delete(&scope, first["id"].as_str().unwrap())
        .unwrap();
    assert!(opening_balances::post_opening_balances(store, &scope, &request).is_err());
    assert!(receipts.list(&scope, 10).unwrap().is_empty());
    let mut fields = first;
    for key in ["id", "book_id", "user_id"] {
        fields.as_object_mut().unwrap().remove(key);
    }
    let legacy = receipts.create(&scope, &fields).unwrap();
    assert_eq!(
        opening_balances::post_opening_balances(store, &scope, &request).unwrap(),
        legacy
    );
    receipts
        .update(
            &scope,
            legacy["id"].as_str().unwrap(),
            &json!({"notes": "unverified change"}),
        )
        .unwrap();
    assert!(matches!(
        opening_balances::post_opening_balances(store, &scope, &request),
        Err(StoreError::Conflict(ref error)) if error.contains("could not be verified")
    ));
    assert_eq!(
        Records::new(store, JOURNAL_ENTRY)
            .list(&scope, 10)
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn sqlite_opening_receipt_is_atomic_and_replayable() {
    let store = vimbai_store::sqlite::SqliteGraph::in_memory().unwrap();
    exercise_atomic_opening(&store);
}

#[test]
fn postgres_opening_receipt_is_atomic_and_replayable() {
    let Some(database) = vimbai_test_support::TestSchema::open("opening_atomic") else {
        eprintln!("postgres opening test skipped: VIMBAI_TEST_POSTGRES is not set");
        return;
    };
    let store = vimbai_store::postgres::PostgresGraph::connect(database.dsn(), 4).unwrap();
    exercise_atomic_opening(&store);
}

fn exercise_depreciation_recovery(store: &(impl vimbai_store::Graph + Sync)) {
    use vimbai_service_accounting::{chart, depreciation, periods};
    use vimbai_store::{StoreError, DEPRECIATION_ENTRY, JOURNAL_ENTRY};

    let scope = BookScope::new("depreciation-writer", "asset-book");
    chart::seed_opening_chart(store, &scope, "business").unwrap();
    let rows = Records::new(store, DEPRECIATION_ENTRY);
    for (asset, amount) in [("asset-a", "30"), ("asset-b", "-1"), ("asset-c", "60")] {
        rows.create(
            &scope,
            &json!({
                "id": asset, "asset_id": asset, "period": "2026-11", "depreciation_amount": amount,
            }),
        )
        .unwrap();
    }
    let month = json!({"period": "2026-11"});
    let interrupted = depreciation::post_month(store, &scope, &month).unwrap_err();
    let progress = interrupted.progress.unwrap();
    assert_eq!(progress["stopped_at"], "asset-b");
    assert_eq!(progress["posted"][0]["id"], "asset-a");
    assert_eq!(progress["total"], "30.00");
    assert!(rows.get(&scope, "asset-c").unwrap()["journal_entry_id"].is_null());

    rows.update(&scope, "asset-b", &json!({"depreciation_amount": "45"}))
        .unwrap();
    let resumed = depreciation::post_month(store, &scope, &month).unwrap();
    assert_eq!(resumed["posted"].as_array().unwrap().len(), 2);
    assert_eq!(resumed["already_posted"][0]["id"], "asset-a");
    assert_eq!(resumed["total"], "105.00");
    let journal = Records::new(store, JOURNAL_ENTRY);
    assert_eq!(journal.list(&scope, 10).unwrap().len(), 3);

    let another_month = json!({"period": "2026-12"});
    let one = json!({"depreciation_entry_id": "asset-a-dec"});
    rows.create(&scope, &json!({
        "id": "asset-a-dec", "asset_id": "asset-a", "period": "2026-12", "depreciation_amount": "30",
    })).unwrap();
    let start = std::sync::Barrier::new(2);
    let (batch, single) = std::thread::scope(|threads| {
        let batch = threads.spawn(|| {
            start.wait();
            depreciation::post_month(store, &scope, &another_month).unwrap()
        });
        let single = threads.spawn(|| {
            start.wait();
            depreciation::post_one(store, &scope, &one).unwrap()
        });
        (batch.join().unwrap(), single.join().unwrap())
    });
    let batch_receipt = batch["posted"]
        .as_array()
        .unwrap()
        .first()
        .or_else(|| batch["already_posted"].as_array().unwrap().first())
        .unwrap();
    assert_eq!(
        batch_receipt["journal_entry_id"],
        single["journal_entry_id"]
    );
    assert_eq!(journal.list(&scope, 10).unwrap().len(), 4);
    assert_eq!(
        ledger_book::verify_chain(store, &scope).unwrap()["valid"],
        true
    );

    periods::close_period(
        store,
        &scope,
        &json!({
            "period": "2026-12", "closes_on": "2026-12-31",
        }),
    )
    .unwrap();
    assert_eq!(depreciation::post_one(store, &scope, &one).unwrap(), single);
    rows.update(
        &scope,
        "asset-a-dec",
        &json!({
            "journal_entry_id": progress["posted"][0]["journal_entry_id"],
        }),
    )
    .unwrap();
    assert!(matches!(
        depreciation::post_one(store, &scope, &one),
        Err(StoreError::Conflict(_))
    ));
}

#[test]
fn sqlite_depreciation_retries_resume_and_races_post_once() {
    let store = vimbai_store::sqlite::SqliteGraph::in_memory().unwrap();
    exercise_depreciation_recovery(&store);
}

#[test]
fn postgres_depreciation_retries_resume_and_races_post_once() {
    let Some(database) = vimbai_test_support::TestSchema::open("depreciation_recovery") else {
        eprintln!("postgres depreciation recovery test skipped: VIMBAI_TEST_POSTGRES is not set");
        return;
    };
    let store = vimbai_store::postgres::PostgresGraph::connect(database.dsn(), 4).unwrap();
    exercise_depreciation_recovery(&store);
}

fn exercise_accrual_reversal(store: &(impl vimbai_store::Graph + Sync)) {
    use vimbai_service_accounting::{accruals, chart, periods};
    use vimbai_store::{StoreError, ACCRUAL, JOURNAL_ENTRY};

    let scope = BookScope::new("writer", "accrual-recovery");
    chart::seed_opening_chart(store, &scope, "business").unwrap();
    let original = accruals::record_accrual(
        store,
        &scope,
        &json!({
            "period": "2026-11", "amount": "48.17", "expense_account": "6100",
        }),
    )
    .unwrap();
    let id = original["id"].as_str().unwrap();
    let request = json!({"accrual_id": id});
    let start = std::sync::Barrier::new(2);
    let (left, right) = std::thread::scope(|threads| {
        let call = || {
            start.wait();
            accruals::reverse_accrual(store, &scope, &request).unwrap()
        };
        let left = threads.spawn(call);
        let right = threads.spawn(call);
        (left.join().unwrap(), right.join().unwrap())
    });
    assert_eq!(left, right);
    assert_eq!(left["reversed_on"], "2026-12-01");
    let journals = Records::new(store, JOURNAL_ENTRY);
    assert_eq!(journals.list(&scope, 10).unwrap().len(), 2);
    assert_eq!(
        ledger_book::verify_chain(store, &scope).unwrap()["valid"],
        true
    );

    periods::close_period(
        store,
        &scope,
        &json!({
            "period": "2026-12", "closes_on": "2026-12-31",
        }),
    )
    .unwrap();
    assert_eq!(
        accruals::reverse_accrual(store, &scope, &request).unwrap(),
        left
    );
    assert!(matches!(
        accruals::reverse_accrual(store, &scope, &json!({"accrual_id": id, "reversed_on": "2026-12-02"})),
        Err(StoreError::Conflict(ref message)) if message.contains("2026-12-01")
    ));
    assert!(matches!(
        accruals::reverse_accrual(store, &BookScope::new("writer", "different-book"), &request),
        Err(StoreError::NotFound)
    ));

    // Simulate a historical journal whose accrual receipt was never stamped.
    let held = Records::new(store, ACCRUAL);
    held.update(
        &scope,
        id,
        &json!({"reversal_entry_id": "", "reversed_on": ""}),
    )
    .unwrap();
    let listed = accruals::list_accruals(store, &scope, &json!({})).unwrap();
    assert_eq!(listed[0]["reversal_entry_id"], left["reversal_entry_id"]);
    assert_eq!(listed[0]["reversal_evidence"], "verified_legacy");
    assert_eq!(
        accruals::reverse_accrual(store, &scope, &request).unwrap(),
        listed[0]
    );
    assert_eq!(held.get(&scope, id).unwrap()["reversal_entry_id"], "");

    held.update(&scope, id, &json!({"amount": "48.18"}))
        .unwrap();
    let listed = accruals::list_accruals(store, &scope, &json!({})).unwrap();
    assert_eq!(listed[0]["reversal_evidence"], "needs_review");
    assert!(matches!(
        accruals::reverse_accrual(store, &scope, &request),
        Err(StoreError::Conflict(_))
    ));
    assert_eq!(journals.list(&scope, 10).unwrap().len(), 2);
}

#[test]
fn sqlite_accrual_reversal_races_replay_and_legacy_links_are_verified() {
    let store = vimbai_store::sqlite::SqliteGraph::in_memory().unwrap();
    exercise_accrual_reversal(&store);
}

#[test]
fn postgres_accrual_reversal_races_replay_and_legacy_links_are_verified() {
    let Some(database) = vimbai_test_support::TestSchema::open("accrual_reversal") else {
        eprintln!("postgres accrual reversal test skipped: VIMBAI_TEST_POSTGRES is not set");
        return;
    };
    let store = vimbai_store::postgres::PostgresGraph::connect(database.dsn(), 4).unwrap();
    exercise_accrual_reversal(&store);
}

fn exercise_initial_accrual(store: &(impl vimbai_store::Graph + Sync)) {
    use vimbai_service_accounting::{accruals, chart, document_currency, periods};
    use vimbai_store::{ACCRUAL, JOURNAL_ENTRY, JOURNAL_LINE};

    let scope = BookScope::new("writer", "initial-accrual");
    chart::seed_opening_chart(store, &scope, "business").unwrap();
    let currency =
        if document_currency::book_currency(store, &scope).expect("the Book's money") == "JPY" {
            "EUR"
        } else {
            "JPY"
        };
    let request = json!({
        "period": "2026-11", "amount": "12345678901234567890.000001",
        "currency": currency, "exchange_rate": "2", "expense_account": "6100",
    });
    let start = std::sync::Barrier::new(2);
    let (left, right) = std::thread::scope(|threads| {
        let post = || {
            start.wait();
            accruals::record_accrual(store, &scope, &request).unwrap()
        };
        let left = threads.spawn(post);
        let right = threads.spawn(post);
        (left.join().unwrap(), right.join().unwrap())
    });
    assert_eq!(left, right);
    assert_eq!(left["amount"], "24691357802469135780.000002");
    assert_eq!(left["document_amount"], "12345678901234567890.000001");
    assert_eq!(left["document_currency"], currency);
    assert_eq!(left["document_rate"], "2.000000");

    let mut changed = request.clone();
    changed["amount"] = json!("5.00");
    assert!(accruals::record_accrual(store, &scope, &changed).is_err());
    let mut inexact = request.clone();
    inexact["period"] = json!("2026-12");
    inexact["amount"] = json!("0.000001");
    inexact["exchange_rate"] = json!("0.5");
    let failure = accruals::record_accrual(store, &scope, &inexact).unwrap_err();
    assert!(failure.to_string().contains("decimal places"));
    inexact["amount"] = json!(0.1);
    let failure = accruals::record_accrual(store, &scope, &inexact).unwrap_err();
    assert!(failure.to_string().contains("decimal string"));

    periods::close_period(
        store,
        &scope,
        &json!({
            "period": "2026-11", "closes_on": "2026-11-30",
        }),
    )
    .unwrap();
    let mut later = request.clone();
    later["created_at"] = json!("2026-12-03");
    assert_eq!(
        accruals::record_accrual(store, &scope, &later).unwrap(),
        left
    );

    let another_book = BookScope::new("writer", "other-initial-accrual");
    assert!(accruals::committed_accrual(store, &another_book, &request)
        .unwrap()
        .is_none());
    assert_eq!(
        Records::new(store, ACCRUAL).list(&scope, 10).unwrap().len(),
        1
    );
    let posted = Records::new(store, JOURNAL_ENTRY)
        .get_with_children(
            &scope,
            left["journal_entry_id"].as_str().unwrap(),
            JOURNAL_LINE,
        )
        .unwrap();
    assert_eq!(posted["lines"][0]["debit"], left["amount"]);
    assert_eq!(posted["lines"][1]["credit"], left["amount"]);
    assert_eq!(
        ledger_book::verify_chain(store, &scope).unwrap()["valid"],
        true
    );

    accruals::reverse_accrual(store, &scope, &json!({"accrual_id": left["id"]})).unwrap();
    assert_eq!(
        accruals::committed_accrual(store, &scope, &request).unwrap(),
        Some(left)
    );
    assert_eq!(
        ledger_book::verify_chain(store, &scope).unwrap()["valid"],
        true
    );
}

#[test]
fn sqlite_initial_accrual_posts_once_with_exact_conversion() {
    let store = vimbai_store::sqlite::SqliteGraph::in_memory().unwrap();
    exercise_initial_accrual(&store);
}

#[test]
fn postgres_initial_accrual_posts_once_with_exact_conversion() {
    let Some(database) = vimbai_test_support::TestSchema::open("initial_accrual") else {
        eprintln!("postgres initial accrual test skipped: VIMBAI_TEST_POSTGRES is not set");
        return;
    };
    let store = vimbai_store::postgres::PostgresGraph::connect(database.dsn(), 4).unwrap();
    exercise_initial_accrual(&store);
}

fn exercise_prepayment_release(
    left: &(impl vimbai_store::Graph + Sync),
    right: &(impl vimbai_store::Graph + Sync),
) {
    use vimbai_service_accounting::{accruals, chart, periods};
    use vimbai_store::{StoreError, JOURNAL_ENTRY, PREPAYMENT};

    let scope = BookScope::new("writer", "release-history");
    chart::seed_opening_chart(left, &scope, "business").unwrap();
    let records = Records::new(left, PREPAYMENT);
    vimbai_service_accounting::cashbook::create_account(
        left,
        &scope,
        &json!({
            "account_name": "Bank", "account_number": "1010", "account_code": "bank",
            "opening_balance": "1000.00",
        }),
    )
    .unwrap();
    let prepayment = accruals::record_prepayment(left, &scope, &json!({
        "reference_number": "INS-HISTORY", "total_amount": "1000.00", "months": "3",
        "covers_from": "2026-01", "paid_from": "bank", "money_account": "1010", "expense_account": "6300",
    })).unwrap();
    let id = prepayment["id"].as_str().unwrap();
    let january = json!({"prepayment_id": prepayment["id"], "period": "2026-01"});
    let february = json!({"prepayment_id": prepayment["id"], "period": "2026-02"});
    let barrier = std::sync::Barrier::new(2);
    let (one, two) = std::thread::scope(|threads| {
        let a = threads.spawn(|| {
            barrier.wait();
            accruals::release_prepayment(left, &scope, &january).unwrap()
        });
        let b = threads.spawn(|| {
            barrier.wait();
            accruals::release_prepayment(right, &scope, &february).unwrap()
        });
        (a.join().unwrap(), b.join().unwrap())
    });
    let jan_entry = &one["release_receipt"]["journal_entry_id"];
    let feb_entry = &two["release_receipt"]["journal_entry_id"];
    assert_ne!(jan_entry, feb_entry);
    assert_eq!(one["release_receipt"]["amount"], "333.340000");
    assert_eq!(two["release_receipt"]["amount"], "333.330000");
    let listed = accruals::list_prepayments(left, &scope, &json!({})).unwrap();
    assert_eq!(listed[0]["still_to_use"], "333.33");
    assert_eq!(listed[0]["release_receipts"].as_array().unwrap().len(), 2);
    periods::close_period(
        left,
        &scope,
        &json!({"period": "2026-01", "closes_on": "2026-01-31"}),
    )
    .unwrap();
    let retry = accruals::release_prepayment(right, &scope, &january).unwrap();
    assert_eq!(retry["release_receipt"], one["release_receipt"]);
    assert_eq!(&retry["released_entry_id"], jan_entry);
    let another_book = BookScope::new("writer", "wrong-book");
    assert!(matches!(
        accruals::release_prepayment(left, &another_book, &january),
        Err(StoreError::NotFound),
    ));

    let march = json!({"prepayment_id": prepayment["id"], "period": "2026-03"});
    let barrier = std::sync::Barrier::new(2);
    let (three, four) = std::thread::scope(|threads| {
        let a = threads.spawn(|| {
            barrier.wait();
            accruals::release_prepayment(left, &scope, &march).unwrap()
        });
        let b = threads.spawn(|| {
            barrier.wait();
            accruals::release_prepayment(right, &scope, &march).unwrap()
        });
        (a.join().unwrap(), b.join().unwrap())
    });
    assert_eq!(three["release_receipt"], four["release_receipt"]);
    assert_eq!(three["still_to_use"], "0.00");

    // Older rows have only release markers. Preserve and verify each month by its scoped journal.
    records
        .update(&scope, id, &json!({"release_receipts": []}))
        .unwrap();
    let legacy = accruals::release_prepayment(left, &scope, &january).unwrap();
    assert_eq!(legacy["release_receipt"]["verification"], "verified_legacy");
    assert_eq!(&legacy["released_entry_id"], jan_entry);
    assert_eq!(
        records.get(&scope, id).unwrap()["release_receipts"],
        json!([])
    );

    // An older interrupted write can leave a journal without a release marker.
    records
        .update(
            &scope,
            id,
            &json!({
                "released": ["2026-01", "2026-02"], "released_entry_id": feb_entry,
            }),
        )
        .unwrap();
    assert!(matches!(
        accruals::release_prepayment(left, &scope, &march),
        Err(StoreError::Conflict(message)) if message.contains("journal review"),
    ));

    let mut corrupted = records.get(&scope, id).unwrap()["schedule"].clone();
    corrupted[0]["amount"] = json!("333.35");
    records
        .update(&scope, id, &json!({"schedule": corrupted}))
        .unwrap();
    let listed = accruals::list_prepayments(right, &scope, &json!({})).unwrap();
    assert_eq!(
        listed[0]["release_receipts"][0]["verification"],
        "needs_review"
    );
    assert!(listed[0]["release_receipts"][0]["journal_entry_id"].is_null());
    assert!(matches!(
        accruals::release_prepayment(right, &scope, &january),
        Err(StoreError::Conflict(message)) if message.contains("journal review"),
    ));
    assert_eq!(
        Records::new(left, JOURNAL_ENTRY)
            .list(&scope, 10)
            .unwrap()
            .len(),
        4
    );
    assert_eq!(
        ledger_book::verify_chain(left, &scope).unwrap()["valid"],
        true
    );
}

#[test]
fn sqlite_concurrent_prepayment_releases_keep_each_receipt() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("persistent.sqlite");
    let left = vimbai_store::sqlite::SqliteGraph::open(&path).unwrap();
    let right = vimbai_store::sqlite::SqliteGraph::open(&path).unwrap();
    exercise_prepayment_release(&left, &right);
}

#[test]
fn postgres_concurrent_prepayment_releases_keep_each_receipt() {
    let Some(database) = vimbai_test_support::TestSchema::open("prepayment_release") else {
        eprintln!("postgres prepayment release test skipped: VIMBAI_TEST_POSTGRES is not set");
        return;
    };
    let left = vimbai_store::postgres::PostgresGraph::connect(database.dsn(), 2).unwrap();
    let right = vimbai_store::postgres::PostgresGraph::connect(database.dsn(), 2).unwrap();
    exercise_prepayment_release(&left, &right);
}

fn exercise_atomic_prepayment(store: &(impl vimbai_store::Graph + Sync)) {
    use vimbai_service_accounting::{accruals, cashbook, chart};
    use vimbai_store::{CASH_BANK_ACCOUNT, CASH_ENTRY, JOURNAL_ENTRY, PREPAYMENT};

    let scope = BookScope::new("writer", "prepay-atomic");
    chart::seed_opening_chart(store, &scope, "business").unwrap();
    let bank = cashbook::create_account(
        store,
        &scope,
        &json!({
            "account_name": "Main Bank", "account_code": "bank", "account_number": "1010",
            "opening_balance": "1200.00",
        }),
    )
    .unwrap();
    let mut request = json!({
        "reference_number": "INS-ATOMIC", "total_amount": "1000.00", "months": "3",
        "covers_from": "2026-01", "paid_from": "missing", "money_account": "1010",
        "expense_account": "6300",
    });
    assert!(accruals::record_prepayment(store, &scope, &request).is_err());
    request["paid_from"] = json!("bank");
    request["money_account"] = json!("1300");
    assert!(accruals::record_prepayment(store, &scope, &request).is_err());
    for kind in [CASH_ENTRY, JOURNAL_ENTRY, PREPAYMENT] {
        assert!(Records::new(store, kind)
            .list(&scope, 10)
            .unwrap()
            .is_empty());
    }
    request["money_account"] = json!("1010");

    let start = std::sync::Barrier::new(2);
    let (one, two) = std::thread::scope(|threads| {
        let post = || {
            start.wait();
            accruals::record_prepayment(store, &scope, &request).unwrap()
        };
        let a = threads.spawn(post);
        let b = threads.spawn(post);
        (a.join().unwrap(), b.join().unwrap())
    });
    assert_eq!(one, two);
    assert_eq!(one["schedule"][0]["amount"], "333.340000");
    let cash = Records::new(store, CASH_ENTRY)
        .get(&scope, one["cash_entry_id"].as_str().unwrap())
        .unwrap();
    assert_eq!(cash["journal_entry_id"], one["journal_entry_id"]);
    assert_eq!(
        Records::new(store, CASH_BANK_ACCOUNT)
            .get(&scope, bank["id"].as_str().unwrap())
            .unwrap()["current_balance"],
        "200.000000"
    );
    for kind in [CASH_ENTRY, JOURNAL_ENTRY, PREPAYMENT] {
        assert_eq!(Records::new(store, kind).list(&scope, 10).unwrap().len(), 1);
    }
    let mut changed = request.clone();
    changed["total_amount"] = json!("900.00");
    assert!(accruals::record_prepayment(store, &scope, &changed).is_err());
    accruals::release_prepayment(
        store,
        &scope,
        &json!({"prepayment_id": one["id"], "period": "2026-01"}),
    )
    .unwrap();
    assert_eq!(
        accruals::record_prepayment(store, &scope, &request).unwrap(),
        one
    );
    assert_eq!(
        ledger_book::verify_chain(store, &scope).unwrap()["valid"],
        true
    );
}

#[test]
fn sqlite_initial_prepayment_commits_once() {
    let store = vimbai_store::sqlite::SqliteGraph::in_memory().unwrap();
    exercise_atomic_prepayment(&store);
}

#[test]
fn postgres_initial_prepayment_commits_once() {
    let Some(database) = vimbai_test_support::TestSchema::open("initial_prepayment") else {
        eprintln!("postgres initial prepayment test skipped: VIMBAI_TEST_POSTGRES is not set");
        return;
    };
    let store = vimbai_store::postgres::PostgresGraph::connect(database.dsn(), 4).unwrap();
    exercise_atomic_prepayment(&store);
}

fn exercise_historical_prepayment_evidence(store: &(impl vimbai_store::Graph + Sync)) {
    use vimbai_service_accounting::{accruals, cashbook, chart};
    use vimbai_store::{StoreError, CASH_ENTRY, JOURNAL_ENTRY, PREPAYMENT};

    let scope = BookScope::new("writer", "historical-prepayments");
    chart::seed_opening_chart(store, &scope, "business").unwrap();
    cashbook::create_account(
        store,
        &scope,
        &json!({
            "account_name": "Bank", "account_number": "1010", "account_code": "bank",
            "opening_balance": "100.00",
        }),
    )
    .unwrap();
    let receipt = accruals::record_prepayment(
        store,
        &scope,
        &json!({
            "reference_number": "INS-LEGACY", "total_amount": "60.00", "months": "2",
            "covers_from": "2026-01", "paid_from": "bank", "money_account": "1010",
            "expense_account": "6300",
        }),
    )
    .unwrap();
    let cash_id = receipt["cash_entry_id"].as_str().unwrap();
    let id = receipt["id"].as_str().unwrap();
    let cash = Records::new(store, CASH_ENTRY);
    let register = Records::new(store, PREPAYMENT);
    let journal = Records::new(store, JOURNAL_ENTRY);
    let evidence = || {
        accruals::list_prepayments(store, &scope, &json!({})).unwrap()[0]["creation_evidence"]
            .clone()
    };
    assert_eq!(evidence()["verification"], "verified");

    let recorded_cash = cash
        .update(&scope, cash_id, &json!({"journal_entry_id": ""}))
        .unwrap();
    assert_eq!(evidence()["verification"], "verified_legacy");
    assert_eq!(cash.get(&scope, cash_id).unwrap(), recorded_cash);
    let release = json!({"prepayment_id": id, "period": "2026-01"});
    let saved = accruals::release_prepayment(store, &scope, &release).unwrap();

    let duplicate = cash
        .create(
            &scope,
            &json!({
                "voucher_number": "INS-LEGACY", "bank_account": "bank", "entry_date": "2026-01-31",
            }),
        )
        .unwrap();
    assert_eq!(evidence()["reason"], "ambiguous_cash_entry");
    let next = json!({"prepayment_id": id, "period": "2026-02"});
    assert!(matches!(
        accruals::release_prepayment(store, &scope, &next),
        Err(StoreError::Conflict(_))
    ));
    assert_eq!(
        accruals::release_prepayment(store, &scope, &release).unwrap(),
        saved
    );
    cash.delete(&scope, duplicate["id"].as_str().unwrap())
        .unwrap();

    let other = BookScope::new("writer", "other-prepayment-book");
    let foreign = cash
        .create(&other, &json!({"voucher_number": "INS-LEGACY"}))
        .unwrap();
    register
        .update(&scope, id, &json!({"cash_entry_id": foreign["id"]}))
        .unwrap();
    assert_eq!(evidence()["reason"], "missing_cash_entry");
    assert!(matches!(
        accruals::release_prepayment(store, &scope, &next),
        Err(StoreError::Conflict(_))
    ));
    register
        .update(&scope, id, &json!({"journal_entry_id": ""}))
        .unwrap();
    assert_eq!(evidence()["reason"], "missing_journal");
    assert_eq!(journal.list(&scope, 10).unwrap().len(), 2);
    assert_eq!(
        ledger_book::verify_chain(store, &scope).unwrap()["valid"],
        true
    );
}

#[test]
fn sqlite_historical_prepayment_evidence_blocks_unverified_releases() {
    exercise_historical_prepayment_evidence(
        &vimbai_store::sqlite::SqliteGraph::in_memory().unwrap(),
    );
}

#[test]
fn postgres_historical_prepayment_evidence_blocks_unverified_releases() {
    let Some(database) = vimbai_test_support::TestSchema::open("historical_prepayment_evidence")
    else {
        eprintln!(
            "postgres historical prepayment evidence test skipped: VIMBAI_TEST_POSTGRES is not set"
        );
        return;
    };
    let store = vimbai_store::postgres::PostgresGraph::connect(database.dsn(), 4).unwrap();
    exercise_historical_prepayment_evidence(&store);
}

fn exercise_unregistered_prepayments(store: &impl vimbai_store::Graph) {
    use vimbai_service_accounting::{accruals, cashbook, chart};
    use vimbai_store::{CASH_ENTRY, JOURNAL_ENTRY, PREPAYMENT};

    let scope = BookScope::new("writer", "reconciliation");
    let other = BookScope::new("writer", "separate-reconciliation");
    let record = |target: &BookScope| {
        chart::seed_opening_chart(store, target, "business").unwrap();
        cashbook::create_account(
            store,
            target,
            &json!({
                "account_name": "Bank", "account_number": "1010", "account_code": "bank",
                "opening_balance": "100.00",
            }),
        )
        .unwrap();
        accruals::record_prepayment(
            store,
            target,
            &json!({
                "reference_number": "INS-ORPHAN", "total_amount": "60.00", "months": "2",
                "covers_from": "2026-01", "paid_from": "bank", "money_account": "1010",
                "expense_account": "6300",
            }),
        )
        .unwrap()
    };
    let receipt = record(&scope);
    let other_receipt = record(&other);
    let register = Records::new(store, PREPAYMENT);
    accruals::release_prepayment(
        store,
        &scope,
        &json!({
            "prepayment_id": receipt["id"], "period": "2026-01",
        }),
    )
    .unwrap();
    let query = json!({"reconciliation": "unregistered"});
    assert_eq!(
        accruals::list_prepayments(store, &scope, &query).unwrap()["items"],
        json!([])
    );
    register
        .delete(&scope, receipt["id"].as_str().unwrap())
        .unwrap();
    register
        .delete(&other, other_receipt["id"].as_str().unwrap())
        .unwrap();

    let first = accruals::list_prepayments(
        store,
        &scope,
        &json!({
            "reconciliation": "unregistered", "limit": 1,
        }),
    )
    .unwrap();
    let cursor = first["next_cursor"].as_str().unwrap();
    let last = accruals::list_prepayments(
        store,
        &scope,
        &json!({
            "reconciliation": "unregistered", "limit": 1, "cursor": cursor,
        }),
    )
    .unwrap();
    assert!(last["next_cursor"].is_null());
    let rows: Vec<_> = [&first, &last]
        .into_iter()
        .flat_map(|page| page["items"].as_array().unwrap())
        .collect();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["journal_entry_id"], receipt["journal_entry_id"]);
    assert_eq!(rows[0]["cash_candidate_id"], receipt["cash_entry_id"]);
    assert_eq!(rows[0]["reason"], "missing_register");
    assert_eq!(rows[0]["verification"], "needs_review");

    Records::new(store, CASH_ENTRY)
        .delete(&scope, receipt["cash_entry_id"].as_str().unwrap())
        .unwrap();
    let missing = accruals::list_prepayments(store, &scope, &query).unwrap();
    assert_eq!(missing["items"][0]["reason"], "missing_cash_entry");
    assert!(missing["items"][0]["cash_candidate_id"].is_null());
    assert_eq!(register.list(&scope, 10).unwrap().len(), 0);
    assert_eq!(
        Records::new(store, JOURNAL_ENTRY)
            .list(&scope, 10)
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        ledger_book::verify_chain(store, &scope).unwrap()["valid"],
        true
    );
}

#[test]
fn sqlite_discovers_unregistered_prepayment_journals_without_reposting() {
    exercise_unregistered_prepayments(&vimbai_store::sqlite::SqliteGraph::in_memory().unwrap());
}

#[test]
fn postgres_discovers_unregistered_prepayment_journals_without_reposting() {
    let Some(database) = vimbai_test_support::TestSchema::open("unregistered_prepayment_scan")
    else {
        eprintln!("postgres unregistered prepayment scan skipped: VIMBAI_TEST_POSTGRES is not set");
        return;
    };
    let store = vimbai_store::postgres::PostgresGraph::connect(database.dsn(), 4).unwrap();
    exercise_unregistered_prepayments(&store);
}

fn exercise_cash_only_prepayment_scan(store: &impl vimbai_store::Graph) {
    use vimbai_service_accounting::{accruals, cashbook, chart};
    use vimbai_store::{CASH_BANK_ACCOUNT, CASH_ENTRY, JOURNAL_ENTRY, PREPAYMENT};

    let scope = BookScope::new("writer", "cash-reconciliation");
    let other = BookScope::new("writer", "other-cash-reconciliation");
    chart::seed_opening_chart(store, &scope, "business").unwrap();
    let bank = cashbook::create_account(
        store,
        &scope,
        &json!({
            "account_name": "Bank", "account_number": "1010", "account_code": "bank",
            "opening_balance": "100.00",
        }),
    )
    .unwrap();
    let recorded = accruals::record_prepayment(
        store,
        &scope,
        &json!({
            "reference_number": "INS-REGISTERED", "total_amount": "20.00", "months": "2",
            "covers_from": "2026-01", "paid_from": "bank", "money_account": "1010",
            "expense_account": "6300",
        }),
    )
    .unwrap();
    let cash = Records::new(store, CASH_ENTRY);
    let fixture = |id: &str, reference: &str, description: &str, status: &str| {
        json!({
            "id": id, "voucher_number": reference, "description": description, "status": status,
            "bank_account": "bank", "account_code": "1300", "book_type": "payments",
            "entry_date": "2026-02-28", "is_debit": false, "base_amount": "15.00",
        })
    };
    cash.create(
        &scope,
        &fixture("a-ordinary", "OTHER", "An ordinary payment", "posted"),
    )
    .unwrap();
    cash.create(
        &scope,
        &fixture("b-draft", "DRAFT", "Prepaid DRAFT", "pending"),
    )
    .unwrap();
    cash.create(
        &scope,
        &fixture(
            "c-orphan",
            "INS-CASH",
            "Prepaid INS-CASH: Insurance",
            "posted",
        ),
    )
    .unwrap();
    let foreign = cash
        .create(
            &other,
            &fixture("d-foreign", "INS-FOREIGN", "Prepaid INS-FOREIGN", "posted"),
        )
        .unwrap();
    cash.update(
        &scope,
        "c-orphan",
        &json!({"journal_entry_id": "missing-link"}),
    )
    .unwrap();
    let before = cash.list(&scope, 10).unwrap();

    let mut cursor = String::new();
    let mut findings = Vec::new();
    for _ in 0..before.len() {
        let page = accruals::list_prepayments(
            store,
            &scope,
            &json!({
                "reconciliation": "cash_only", "cursor": cursor, "limit": 1,
            }),
        )
        .unwrap();
        findings.extend(page["items"].as_array().unwrap().iter().cloned());
        let Some(next) = page["next_cursor"].as_str() else {
            break;
        };
        cursor = next.to_owned();
    }
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["cash_entry_id"], "c-orphan");
    assert_eq!(findings[0]["reference_number"], "INS-CASH");
    assert_eq!(findings[0]["reason"], "cash_without_journal");
    assert_eq!(findings[0]["verification"], "needs_review");
    assert!(findings[0]["journal_entry_id"].is_null());
    assert_eq!(cash.list(&scope, 10).unwrap(), before);
    assert_eq!(
        Records::new(store, CASH_BANK_ACCOUNT)
            .get(&scope, bank["id"].as_str().unwrap())
            .unwrap()["current_balance"],
        "80.000000"
    );

    // A surviving journal keeps its cash out of the cash-only scan, even with no register row.
    Records::new(store, PREPAYMENT)
        .delete(&scope, recorded["id"].as_str().unwrap())
        .unwrap();
    let report =
        accruals::list_prepayments(store, &scope, &json!({"reconciliation": "cash_only"})).unwrap();
    assert_eq!(report["items"].as_array().unwrap(), &findings);
    assert_eq!(
        Records::new(store, JOURNAL_ENTRY)
            .list(&scope, 10)
            .unwrap()
            .len(),
        1
    );
    let other_report =
        accruals::list_prepayments(store, &other, &json!({"reconciliation": "cash_only"})).unwrap();
    assert_eq!(other_report["items"][0]["cash_entry_id"], foreign["id"]);
}

#[test]
fn sqlite_cash_only_prepayment_scan_is_scoped_and_read_only() {
    exercise_cash_only_prepayment_scan(&vimbai_store::sqlite::SqliteGraph::in_memory().unwrap());
}

#[test]
fn postgres_cash_only_prepayment_scan_is_scoped_and_read_only() {
    let Some(database) = vimbai_test_support::TestSchema::open("cash_only_prepayment_scan") else {
        eprintln!("postgres cash-only prepayment scan skipped: VIMBAI_TEST_POSTGRES is not set");
        return;
    };
    let store = vimbai_store::postgres::PostgresGraph::connect(database.dsn(), 4).unwrap();
    exercise_cash_only_prepayment_scan(&store);
}

fn exercise_prepayment_cash_reference_guard(store: &impl vimbai_store::Graph) {
    use vimbai_service_accounting::{accruals, cashbook, chart};
    use vimbai_store::{
        StoreError, CASH_BANK_ACCOUNT, CASH_ENTRY, JOURNAL_ENTRY, JOURNAL_LINE, PREPAYMENT,
    };

    let local = BookScope::new("writer", "cash-reference-guard");
    let other = BookScope::new("writer", "other-cash-reference-guard");
    let prepare = |scope: &BookScope| {
        chart::seed_opening_chart(store, scope, "business").unwrap();
        cashbook::create_account(
            store,
            scope,
            &json!({
                "account_name": "Bank", "account_number": "1010", "account_code": "bank",
                "opening_balance": "100.00",
            }),
        )
        .unwrap()
    };
    let bank = prepare(&local);
    prepare(&other);
    let cash = Records::new(store, CASH_ENTRY);
    cash.create(&local, &json!({
        "id": "historical-cash", "voucher_number": "HISTORIC", "description": "Prepaid HISTORIC: Insurance",
        "status": "posted", "bank_account": "bank", "account_code": "1300", "book_type": "payments",
        "entry_date": "2026-01-31", "is_debit": false, "base_amount": "15.00",
    })).unwrap();

    let mut request = json!({
        "reference_number": " HISTORIC ", "total_amount": "70.00", "months": "2",
        "covers_from": "2026-02", "paid_from": "bank", "money_account": "1010",
        "expense_account": "6300",
    });
    assert!(matches!(
        accruals::record_prepayment(store, &local, &request),
        Err(StoreError::Conflict(message)) if message.contains("prepayment cash entry already uses"),
    ));
    for kind in [JOURNAL_ENTRY, JOURNAL_LINE, PREPAYMENT] {
        assert!(Records::new(store, kind)
            .list(&local, 10)
            .unwrap()
            .is_empty());
    }
    assert_eq!(cash.list(&local, 10).unwrap().len(), 1);
    assert_eq!(
        Records::new(store, CASH_BANK_ACCOUNT)
            .get(&local, bank["id"].as_str().unwrap())
            .unwrap()["current_balance"],
        "100.000000"
    );
    assert_eq!(
        store.store_journal_tip(&local).unwrap(),
        vimbai_ledger_core::hash_chain::GENESIS_HASH
    );

    request["reference_number"] = json!("HISTORIC");
    let other_saved = accruals::record_prepayment(store, &other, &request).unwrap();
    assert_eq!(
        accruals::record_prepayment(store, &other, &request).unwrap(),
        other_saved
    );

    cash.create(&local, &json!({
        "id": "ordinary-cash", "voucher_number": "ORDINARY", "description": "An unrelated payment",
        "status": "posted", "bank_account": "bank", "account_code": "1300", "book_type": "payments",
        "entry_date": "2026-01-31", "is_debit": false, "base_amount": "15.00",
    })).unwrap();
    request["reference_number"] = json!("ORDINARY");
    let local_saved = accruals::record_prepayment(store, &local, &request).unwrap();
    assert_eq!(
        accruals::record_prepayment(store, &local, &request).unwrap(),
        local_saved
    );
    assert_eq!(
        Records::new(store, JOURNAL_ENTRY)
            .list(&local, 10)
            .unwrap()
            .len(),
        1
    );
    assert_eq!(cash.list(&local, 10).unwrap().len(), 3);
    assert_eq!(
        ledger_book::verify_chain(store, &local).unwrap()["valid"],
        true
    );
}

#[test]
fn sqlite_prepayment_rejects_an_existing_historical_cash_reference() {
    exercise_prepayment_cash_reference_guard(
        &vimbai_store::sqlite::SqliteGraph::in_memory().unwrap(),
    );
}

#[test]
fn postgres_prepayment_rejects_an_existing_historical_cash_reference() {
    let Some(database) = vimbai_test_support::TestSchema::open("prepayment_cash_reference_guard")
    else {
        eprintln!(
            "postgres prepayment cash reference guard skipped: VIMBAI_TEST_POSTGRES is not set"
        );
        return;
    };
    let store = vimbai_store::postgres::PostgresGraph::connect(database.dsn(), 4).unwrap();
    exercise_prepayment_cash_reference_guard(&store);
}

fn exercise_prepayment_register_preview(store: &impl vimbai_store::Graph) {
    use vimbai_service_accounting::{accruals, cashbook, chart};
    use vimbai_store::{StoreError, CASH_ENTRY, JOURNAL_ENTRY, PREPAYMENT};

    let scope = BookScope::new("writer", "prepayment-preview");
    chart::seed_opening_chart(store, &scope, "business").unwrap();
    cashbook::create_account(
        store,
        &scope,
        &json!({
            "account_name": "Bank", "account_number": "1010", "account_code": "bank",
            "opening_balance": "1100.00",
        }),
    )
    .unwrap();
    let original = accruals::record_prepayment(
        store,
        &scope,
        &json!({
            "reference_number": "INS-PREVIEW", "total_amount": "1000.00", "months": "3",
            "covers_from": "2026-01", "paid_from": "bank", "money_account": "1010",
            "expense_account": "6300",
        }),
    )
    .unwrap();
    let query = json!({
        "reconciliation": "register_preview", "journal_entry_id": original["journal_entry_id"],
        "covers_from": "2026-01", "expense_account": "6300", "months": 3,
    });
    let preview = || accruals::list_prepayments(store, &scope, &query);
    assert!(matches!(preview(), Err(StoreError::Conflict(_))));
    accruals::release_prepayment(
        store,
        &scope,
        &json!({
            "prepayment_id": original["id"], "period": "2026-01",
        }),
    )
    .unwrap();
    let register = Records::new(store, PREPAYMENT);
    register
        .delete(&scope, original["id"].as_str().unwrap())
        .unwrap();

    let proposal = preview().unwrap();
    assert_eq!(proposal["status"], "draft");
    assert_eq!(
        proposal["register"]["journal_entry_id"],
        original["journal_entry_id"]
    );
    assert_eq!(
        proposal["register"]["cash_entry_id"],
        original["cash_entry_id"]
    );
    assert!(proposal["register"]["id"].is_null());
    assert_eq!(
        proposal["schedule"],
        json!([
            {"period": "2026-01", "amount": "333.340000", "has_release_journal": true},
            {"period": "2026-02", "amount": "333.330000", "has_release_journal": false},
            {"period": "2026-03", "amount": "333.330000", "has_release_journal": false},
        ])
    );
    let mut wrong = query.clone();
    wrong["covers_from"] = json!("2026-02");
    assert!(matches!(
        accruals::list_prepayments(store, &scope, &wrong),
        Err(StoreError::Conflict(_))
    ));
    let other = BookScope::new("writer", "other-preview");
    chart::seed_opening_chart(store, &other, "business").unwrap();
    assert!(matches!(
        accruals::list_prepayments(store, &other, &query),
        Err(StoreError::NotFound)
    ));

    assert!(register.list(&scope, 10).unwrap().is_empty());
    assert_eq!(
        Records::new(store, CASH_ENTRY)
            .list(&scope, 10)
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        Records::new(store, JOURNAL_ENTRY)
            .list(&scope, 10)
            .unwrap()
            .len(),
        2
    );

    ledger_book::reverse_entry(
        store,
        &scope,
        original["journal_entry_id"].as_str().unwrap(),
        Some("2026-02-01"),
    )
    .unwrap();
    assert!(
        matches!(preview(), Err(StoreError::Conflict(message)) if message.contains("posted reversal"))
    );
    assert!(register.list(&scope, 10).unwrap().is_empty());
    assert_eq!(
        ledger_book::verify_chain(store, &scope).unwrap()["valid"],
        true
    );
}

#[test]
fn sqlite_prepayment_register_preview_preserves_source_records() {
    exercise_prepayment_register_preview(&vimbai_store::sqlite::SqliteGraph::in_memory().unwrap());
}

#[test]
fn postgres_prepayment_register_preview_preserves_source_records() {
    let Some(database) = vimbai_test_support::TestSchema::open("prepayment_register_preview")
    else {
        eprintln!("postgres prepayment register preview skipped: VIMBAI_TEST_POSTGRES is not set");
        return;
    };
    let store = vimbai_store::postgres::PostgresGraph::connect(database.dsn(), 4).unwrap();
    exercise_prepayment_register_preview(&store);
}

fn exercise_prepayment_restore(store: &(impl vimbai_store::Graph + Sync)) {
    use vimbai_service_accounting::{accruals, cashbook, chart};
    use vimbai_store::{StoreError, CASH_BANK_ACCOUNT, CASH_ENTRY, JOURNAL_ENTRY, PREPAYMENT};
    let scope = BookScope::new("writer", "register-restore");
    chart::seed_opening_chart(store, &scope, "business").unwrap();
    let bank = cashbook::create_account(
        store,
        &scope,
        &json!({
            "account_name": "Bank", "account_number": "1010", "account_code": "bank",
            "opening_balance": "200.00",
        }),
    )
    .unwrap();
    let original = |reference| {
        accruals::record_prepayment(store, &scope, &json!({
        "reference_number": reference, "total_amount": "60.00", "months": "2",
        "covers_from": "2026-01", "paid_from": "bank", "money_account": "1010", "expense_account": "6300",
    })).unwrap()
    };
    let first = original("INS-RESTORE");
    let register = Records::new(store, PREPAYMENT);
    register
        .delete(&scope, first["id"].as_str().unwrap())
        .unwrap();
    let prepare = |source: &Value, months| {
        let mut request = json!({
            "reconciliation": "register_preview", "journal_entry_id": source["journal_entry_id"],
            "covers_from": "2026-01", "expense_account": "6300", "months": months,
        });
        let preview = accruals::list_prepayments(store, &scope, &request).unwrap();
        request["reconciliation"] = json!("restore_register");
        request["restore_token"] = preview["restore_token"].clone();
        request
    };
    let request = prepare(&first, 2);
    let mut stale = request.clone();
    stale["months"] = json!(3);
    assert!(matches!(
        accruals::record_prepayment(store, &scope, &stale),
        Err(StoreError::Conflict(_))
    ));
    let cash = Records::new(store, CASH_ENTRY);
    let cash_id = first["cash_entry_id"].as_str().unwrap();
    let before_cash = cash.get(&scope, cash_id).unwrap();
    let tip = store.store_journal_tip(&scope).unwrap();
    let start = std::sync::Barrier::new(2);
    let (a, b) = std::thread::scope(|threads| {
        let restore = || {
            start.wait();
            accruals::record_prepayment(store, &scope, &request).unwrap()
        };
        let a = threads.spawn(restore);
        let b = threads.spawn(restore);
        (a.join().unwrap(), b.join().unwrap())
    });
    assert_eq!(a, b);
    assert_eq!(a["journal_entry_id"], first["journal_entry_id"]);
    assert_eq!(a["cash_entry_id"], first["cash_entry_id"]);
    assert_eq!(a["schedule"], first["schedule"]);
    assert_eq!(register.list(&scope, 10).unwrap().len(), 1);
    assert_eq!(cash.get(&scope, cash_id).unwrap(), before_cash);
    assert_eq!(store.store_journal_tip(&scope).unwrap(), tip);
    assert_eq!(
        Records::new(store, CASH_BANK_ACCOUNT)
            .get(&scope, bank["id"].as_str().unwrap())
            .unwrap()["current_balance"],
        "140.000000"
    );
    let second = original("INS-OUTSIDE-PREVIEW");
    accruals::release_prepayment(
        store,
        &scope,
        &json!({
            "prepayment_id": second["id"], "period": "2026-02",
        }),
    )
    .unwrap();
    register
        .delete(&scope, second["id"].as_str().unwrap())
        .unwrap();
    let shortened = prepare(&second, 1);
    assert!(matches!(
        accruals::record_prepayment(store, &scope, &shortened),
        Err(StoreError::Conflict(_))
    ));
    assert_eq!(register.list(&scope, 10).unwrap().len(), 1);
    assert_eq!(
        Records::new(store, JOURNAL_ENTRY)
            .list(&scope, 10)
            .unwrap()
            .len(),
        3
    );
    let release = accruals::release_prepayment(
        store,
        &scope,
        &json!({
            "prepayment_id": a["id"], "period": "2026-01",
        }),
    )
    .unwrap();
    assert_eq!(release["release_receipt"]["amount"], "30.000000");
    assert_eq!(
        accruals::record_prepayment(store, &scope, &request).unwrap(),
        a
    );
}

#[test]
fn sqlite_restores_prepayment_register_without_reposting() {
    exercise_prepayment_restore(&vimbai_store::sqlite::SqliteGraph::in_memory().unwrap());
}

#[test]
fn postgres_restores_prepayment_register_without_reposting() {
    let Some(database) = vimbai_test_support::TestSchema::open("prepayment_restore") else {
        eprintln!("postgres register restoration skipped: VIMBAI_TEST_POSTGRES is not set");
        return;
    };
    let store = vimbai_store::postgres::PostgresGraph::connect(database.dsn(), 4).unwrap();
    exercise_prepayment_restore(&store);
}

#![forbid(unsafe_code)]
//! ADR-015 from outside the crates that follow it: a posting finds its account, opens an ordinary one marked provisional,
//! or is refused naming the setting a person has to make; it never invents a control account; and a provisional account's
//! balance moves by a posted transfer, never by rewriting history. The acceptance tests named in
//! `docs/architecture/posting-account-resolution.md`.

use serde_json::{json, Value};
use vimbai_ledger_services::accounts::{account_for_purpose, plan_opening, NEVER_OPENED};
use vimbai_service_accounting::{cashbook, chart, facts, ledger_book};
use vimbai_store::fake::MemoryGraph;
use vimbai_store::postgres::PostgresGraph;
use vimbai_store::sqlite::SqliteGraph;
use vimbai_store::{BookScope, Graph, Records, LEDGER_ACCOUNT};
use vimbai_test_support::TestSchema;

fn scope() -> BookScope {
    BookScope::new("user-1", "book-resolution")
}

fn chart_size(graph: &(impl Graph + ?Sized)) -> usize {
    Records::new(graph, LEDGER_ACCOUNT)
        .every(&scope())
        .expect("the chart")
        .len()
}

/// A Book with the business chart and one registered bank account.
fn opened(graph: &(impl Graph + ?Sized)) {
    chart::seed_opening_chart(graph, &scope(), "business").expect("a chart");
    cashbook::create_account(
        graph,
        &scope(),
        &json!({"account_code": "BANK-1", "account_name": "Bank", "account_type": "bank", "account_number": "1010"}),
    )
    .expect("a bank account");
}

#[test]
fn missing_control_mapping_refuses_without_writing() {
    // a Book whose chart holds nothing a control purpose could be answered by
    let graph = MemoryGraph::new();
    Records::new(&graph, LEDGER_ACCOUNT)
        .create(
            &scope(),
            &json!({"account_number": "6100", "name": "Rent", "account_type": "expense", "normal_balance": "debit"}),
        )
        .expect("one account");
    for (role, setting) in NEVER_OPENED {
        let refused = account_for_purpose(&graph, &scope(), "", role, "")
            .expect_err("a control purpose is never answered by guessing");
        let said = refused.to_string();
        assert!(
            said.contains(&format!(
                "Set {setting} for this Book before recording this"
            )),
            "{role}: {said}"
        );
        let planned = plan_opening(&[], "book", "Anything", "asset", role, None)
            .expect_err("a control purpose is never planned either");
        assert!(planned.to_string().contains(setting), "{role}");
    }
    assert_eq!(chart_size(&graph), 1, "nothing was written");

    // the receipt that needs the receivables control account is refused, and names the setting
    let refused = vimbai_service_accounting::subsidiary_journals::create_receipt(
        &graph,
        &scope(),
        &json!({"receipt_number": "R-1", "entry_date": "2026-11-20", "amount": "10.00",
                "bank_account": "6100", "document_reference": "INV-1"}),
    );
    assert!(refused.is_err());
    assert_eq!(chart_size(&graph), 1, "nothing was written");
}

#[test]
fn rehearsal_and_rollback_leave_the_chart_unchanged() {
    let graph = MemoryGraph::new();
    opened(&graph);
    let before = chart_size(&graph);
    let fact = json!({"what": "spent", "entry_date": "2026-10-05", "amount": "12.50",
                      "account": "courier fees", "reference_number": "C-1", "rehearse": true});
    let told = facts::record_fact(&graph, &scope(), &fact).expect("a rehearsal");
    assert_eq!(told["posted"], json!(false));
    assert_eq!(told["would_open"]["name"], json!("Courier fees"));
    assert_eq!(chart_size(&graph), before, "a rehearsal opens nothing");

    let mut posted = fact.clone();
    posted["rehearse"] = json!(false);
    facts::record_fact(&graph, &scope(), &posted).expect("posted");
    assert_eq!(chart_size(&graph), before + 1);

    // the same reference again is refused after the new account was planned for it; the account it would have opened is
    // taken back
    let mut repeated = posted.clone();
    repeated["account"] = json!("ferry tickets");
    facts::record_fact(&graph, &scope(), &repeated).expect_err("the same reference twice");
    assert_eq!(
        chart_size(&graph),
        before + 1,
        "the refused fact left the chart as it was"
    );
}

fn concurrent_retries_create_one_provisional_account(graph: &(impl Graph + Sync + ?Sized)) {
    opened(graph);
    let before = chart_size(graph);
    std::thread::scope(|threads| {
        for n in 0..8 {
            threads.spawn(move || {
                facts::record_fact(
                    graph,
                    &scope(),
                    &json!({"what": "spent", "entry_date": "2026-10-05", "amount": "3.00",
                            "account": "courier fees", "reference_number": format!("C-{n}")}),
                )
                .expect("each fact posts");
            });
        }
    });
    let chart = Records::new(graph, LEDGER_ACCOUNT)
        .every(&scope())
        .expect("the chart");
    let opened: Vec<&Value> = chart
        .iter()
        .filter(|account| account["name"] == json!("Courier fees"))
        .collect();
    assert_eq!(
        opened.len(),
        1,
        "one account, however many postings opened it: {opened:?}"
    );
    assert_eq!(opened[0]["provisional"], json!(true));
    assert_eq!(chart.len(), before + 1);
    let number = opened[0]["account_number"].as_str().expect("a number");
    let balance =
        ledger_book::account_balance(graph, &scope(), opened[0], None).expect("a balance");
    assert_eq!(
        balance.to_every_place(),
        vimbai_common::Money::parse("24").unwrap().to_every_place(),
        "all eight reached {number}"
    );

    // a retry after a lost response is the same fact: refused, not posted twice
    facts::record_fact(
        graph,
        &scope(),
        &json!({"what": "spent", "entry_date": "2026-10-05", "amount": "3.00",
                "account": "courier fees", "reference_number": "C-0"}),
    )
    .expect_err("a retry of the same reference");
}

#[test]
fn concurrent_retries_create_one_provisional_account_and_one_entry() {
    let folder = std::env::temp_dir().join(format!("vimbai-resolution-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("a folder");
    let path = folder.join("book.db");
    let _ = std::fs::remove_file(&path);
    concurrent_retries_create_one_provisional_account(&SqliteGraph::open(&path).expect("a store"));
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn concurrent_retries_create_one_provisional_account_and_one_entry_on_postgres() {
    let Some(database) = TestSchema::open("vimbai_account_resolution") else {
        eprintln!("no VIMBAI_TEST_POSTGRES, so this skips");
        return;
    };
    concurrent_retries_create_one_provisional_account(
        &PostgresGraph::connect(database.dsn(), 8).expect("a store"),
    );
}

#[test]
fn reclassification_posts_a_transfer_without_rewriting_history() {
    let graph = MemoryGraph::new();
    opened(&graph);
    for (day, amount) in [("2026-10-05", "12.50"), ("2026-10-09", "7.25")] {
        facts::record_fact(
            &graph,
            &scope(),
            &json!({"what": "spent", "entry_date": day, "amount": amount, "account": "courier fees"}),
        )
        .expect("posted");
    }
    let chart = ledger_book::accounts(&graph, &scope()).expect("the chart");
    let provisional = chart
        .iter()
        .find(|account| account["name"] == json!("Courier fees"))
        .expect("the provisional account")
        .clone();
    let from = provisional["account_number"].as_str().unwrap().to_string();
    let entries_before =
        ledger_book::list_entries(&graph, &scope(), &json!({})).expect("the journal");

    let moved = ledger_book::reclassify(
        &graph,
        &scope(),
        &json!({"from_account": from, "to_account": "6300", "entry_date": "2026-10-31",
                "reason": "courier fees are office expenses"}),
    )
    .expect("moved");
    assert_eq!(moved["source_module"], json!("Reclassification"));

    let office = ledger_book::get_account(&graph, &scope(), "6300").expect("office expenses");
    assert_eq!(
        ledger_book::account_balance(&graph, &scope(), &office, None)
            .unwrap()
            .to_every_place(),
        vimbai_common::Money::parse("19.75")
            .unwrap()
            .to_every_place()
    );
    assert!(
        ledger_book::account_balance(&graph, &scope(), &provisional, None)
            .unwrap()
            .is_zero()
    );
    // the two postings are still there as they were, and the journal balances
    let after = ledger_book::list_entries(&graph, &scope(), &json!({})).expect("the journal");
    let count = |list: &Value| {
        list.as_array()
            .or_else(|| list["results"].as_array())
            .map_or(0, Vec::len)
    };
    assert_eq!(count(&after), count(&entries_before) + 1);
    let chain = ledger_book::verify_chain(&graph, &scope()).expect("a chain");
    assert_eq!(chain["valid"], json!(true), "{chain}");
    let trial = ledger_book::trial_balance(&graph, &scope(), &json!({})).expect("a trial balance");
    assert_eq!(trial["is_balanced"], json!(true));

    // the same move twice moves nothing twice
    ledger_book::reclassify(
        &graph,
        &scope(),
        &json!({"from_account": from, "to_account": "6300", "entry_date": "2026-10-31"}),
    )
    .expect_err("nothing left to move");
}

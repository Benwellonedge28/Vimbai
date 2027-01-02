#![forbid(unsafe_code)]
//! The roadmap's proof for the ledger's services: the trial balance, the profit and loss and the balance sheet agree with the
//! entries for any two dates.
//!
//! A Book is given two years of random trading, with refunds bigger than the month's sales, a contra asset, amounts of up to
//! six decimal places and a year's close, all posted through Accounting. Then, for many pairs of dates, the statements
//! Accounting serves are compared with the ledger's services, and the ledger's services check each statement against the
//! entries and against the other two. The generator is seeded, so a failure names the seed that reproduces it.

use serde_json::{json, Value};
use vimbai_common::Money;
use vimbai_ledger_services::statements::{Ledger, CLOSING_ENTRY_MODULE};
use vimbai_service_accounting::ledger_book;
use vimbai_store::fake::MemoryGraph;
use vimbai_store::{BookScope, Records, JOURNAL_ENTRY, JOURNAL_LINE, LEDGER_ACCOUNT};

struct Seeded(u64);

impl Seeded {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn below(&mut self, bound: u64) -> u64 {
        self.next() % bound
    }

    fn amount(&mut self) -> String {
        format!("{}.{:06}", 1 + self.below(50_000), self.below(1_000_000))
    }

    fn day(&mut self) -> String {
        let year = 2025 + self.below(2);
        let month = 1 + self.below(12);
        let day = 1 + self.below(28);
        format!("{year}-{month:02}-{day:02}")
    }
}

const CHART: [(&str, &str, &str, &str); 9] = [
    ("1000", "Bank", "asset", "debit"),
    ("1200", "Customers", "asset", "debit"),
    ("1600", "Accumulated depreciation", "asset", "credit"),
    ("2000", "Suppliers", "liability", "credit"),
    ("3000", "Capital", "equity", "credit"),
    ("3100", "Retained earnings", "equity", "credit"),
    ("4000", "Sales", "revenue", "credit"),
    ("5000", "Rent", "expense", "debit"),
    ("5100", "Depreciation", "expense", "debit"),
];

fn scope() -> BookScope {
    BookScope::new("user-1", "book-statements")
}

fn line(account: &str, debit: &str, credit: &str) -> Value {
    json!({"account_number": account, "debit": debit, "credit": credit})
}

fn post(graph: &MemoryGraph, date: &str, module: &str, lines: Vec<Value>) {
    ledger_book::create_entry(
        graph,
        &scope(),
        &json!({"entry_date": date, "description": "trading", "status": "posted", "source_module": module, "lines": lines}),
    )
    .unwrap_or_else(|error| panic!("an entry of {date}: {error}"));
}

fn ledger(graph: &MemoryGraph) -> Ledger {
    let chart = Records::new(graph, LEDGER_ACCOUNT)
        .every(&scope())
        .expect("the chart");
    let entries = Records::new(graph, JOURNAL_ENTRY)
        .every_with_children(&scope(), JOURNAL_LINE)
        .expect("the journal");
    Ledger::read(&chart, &entries).expect("the ledger")
}

/// Two years of trading in a random order of days, then the close of the first year.
fn traded(seed: u64) -> MemoryGraph {
    let graph = MemoryGraph::new();
    for (number, name, kind, side) in CHART {
        ledger_book::create_account(
            &graph,
            &scope(),
            &json!({"account_number": number, "name": name, "account_type": kind, "normal_balance": side}),
        )
        .expect("an account");
    }
    let mut seed = Seeded(seed);
    post(
        &graph,
        "2025-01-01",
        "Manual",
        vec![
            line("1000", "100000.00", "0"),
            line("3000", "0", "100000.00"),
        ],
    );
    for _ in 0..120 {
        let day = seed.day();
        let amount = seed.amount();
        let lines = match seed.below(6) {
            0 => vec![line("1200", &amount, "0"), line("4000", "0", &amount)],
            // a refund, often bigger than the month's sales
            1 => vec![line("4000", &amount, "0"), line("1000", "0", &amount)],
            2 => vec![line("5000", &amount, "0"), line("2000", "0", &amount)],
            3 => vec![line("5100", &amount, "0"), line("1600", "0", &amount)],
            4 => vec![line("1000", &amount, "0"), line("1200", "0", &amount)],
            _ => vec![line("2000", &amount, "0"), line("1000", "0", &amount)],
        };
        post(&graph, &day, "Manual", lines);
    }
    // the close of 2025, dated the first day of 2026: it empties 2025's revenue and expense into retained earnings
    let year = ledger(&graph).moved(None, Some("2025-12-31"), false);
    let mut lines = Vec::new();
    let mut profit = Money::zero();
    for (number, _, kind, _) in CHART {
        if kind != "revenue" && kind != "expense" {
            continue;
        }
        let Some((debit, credit)) = year.get(number) else {
            continue;
        };
        let net = debit.minus(credit);
        if net.is_zero() {
            continue;
        }
        profit = profit.minus(&net);
        lines.push(if net > Money::zero() {
            line(number, "0", &(net).to_every_place())
        } else {
            line(number, &(Money::zero().minus(&net).to_every_place()), "0")
        });
    }
    lines.push(if profit >= Money::zero() {
        line("3100", "0", &(profit).to_every_place())
    } else {
        line(
            "3100",
            &(Money::zero().minus(&profit).to_every_place()),
            "0",
        )
    });
    post(&graph, "2026-01-01", CLOSING_ENTRY_MODULE, lines);
    graph
}

fn amount(value: &Value) -> Money {
    Money::parse(value.as_str().unwrap_or("0")).expect("an amount")
}

#[test]
fn trial_balance_profit_and_loss_and_balance_sheet_agree_with_the_entries_for_any_two_dates() {
    for seed in [0x5EED_0001_u64, 0xC0FF_EE42, 0xDEAD_BEEF_1234] {
        let graph = traded(seed);
        let ledger = ledger(&graph);
        assert!(ledger.journal.len() > 100, "seed {seed:#x}");
        let mut dates = Seeded(seed ^ 0xA5A5);
        let mut pairs: Vec<(String, String)> = vec![
            ("2025-01-01".into(), "2025-12-31".into()),
            ("2026-01-01".into(), "2026-12-31".into()),
            ("2025-01-01".into(), "2026-12-31".into()),
            ("2025-12-31".into(), "2026-01-01".into()),
        ];
        for _ in 0..40 {
            let (one, two) = (dates.day(), dates.day());
            pairs.push(if one <= two { (one, two) } else { (two, one) });
        }
        for (from, until) in pairs {
            let said = format!("seed {seed:#x}, {from} to {until}");
            assert_eq!(ledger.check(&from, &until), Vec::<String>::new(), "{said}");

            let statement = ledger_book::income_statement(
                &graph,
                &scope(),
                &json!({"start_date": from, "end_date": until}),
            )
            .expect("an income statement");
            assert_eq!(
                amount(&statement["net_income"]),
                ledger.profit_and_loss(&from, &until).net,
                "{said}"
            );

            let trial = ledger_book::trial_balance(&graph, &scope(), &json!({"as_of_date": until}))
                .expect("a trial balance");
            let ours = ledger.trial_balance(Some(&until));
            assert_eq!(trial["is_balanced"], json!(true), "{said}");
            assert_eq!(amount(&trial["total_debits"]), ours.total_debits, "{said}");
            assert_eq!(
                amount(&trial["total_credits"]),
                ours.total_credits,
                "{said}"
            );

            let sheet = ledger_book::balance_sheet(&graph, &scope(), &json!({"as_of_date": until}))
                .expect("a balance sheet");
            let ours = ledger.balance_sheet(&until);
            assert!(ours.balances(), "{said}");
            assert_eq!(amount(&sheet["total_assets"]), ours.total_assets, "{said}");
            assert_eq!(
                amount(&sheet["total_liabilities_equity"]),
                ours.total_liabilities.plus(&ours.total_equity),
                "{said}"
            );
        }
    }
}

#[test]
fn a_statement_that_left_a_line_out_would_be_caught() {
    let graph = traded(7);
    let mut ledger = ledger(&graph);
    // take one revenue line out of an entry, as a statement that dropped it would
    let entry = ledger
        .journal
        .iter_mut()
        .find(|entry| {
            entry.date.starts_with("2026") && entry.lines.iter().any(|line| line.account == "4000")
        })
        .expect("a sale in 2026");
    entry.lines.retain(|line| line.account != "4000");
    let found = ledger.check("2026-01-01", "2026-12-31").join("\n");
    assert!(found.contains("does not balance"), "{found}");
}

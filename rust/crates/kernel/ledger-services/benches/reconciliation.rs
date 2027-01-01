//! What reconciling a thousand rows costs, and that a book row with no partner stays unresolved though the totals are alike. Run with `cargo bench -p vimbai_ledger_services --bench reconciliation`.

#![forbid(unsafe_code)]

use vimbai_common::Money;
use vimbai_ledger_services::reconciliation::matching::reconcile;
use vimbai_ledger_services::reconciliation::tolerance_policy::TolerancePolicy;
use vimbai_ledger_services::reconciliation::Row;

fn main() {
    let row = |id: String, reference: String| Row {
        id,
        source_id: None,
        edition: 1,
        day: "2026-03-02".into(),
        currency: "USD".into(),
        amount: Money::parse("10").expect("an amount"),
        reference,
    };
    let book: Vec<Row> = (0..1001)
        .map(|n| row(format!("book-{n}"), format!("R{n}")))
        .collect();
    let bank: Vec<Row> = (0..1000)
        .map(|n| row(format!("bank-{n}"), format!("R{n}")))
        .collect();
    let started = std::time::Instant::now();
    let outcome = reconcile(&book, &bank, &TolerancePolicy::default(), true);
    let elapsed = started.elapsed();
    assert_eq!(outcome.matched.len(), 1000);
    assert_eq!(
        outcome.unmatched,
        vec!["book-1000".to_owned()],
        "the book row with no partner stays unresolved"
    );
    println!("1,001 book rows reconciled against 1,000 bank rows in {elapsed:?}; the one without a partner stayed unresolved");
}

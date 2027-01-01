//! What a budget does to the same sum: a small one stops and says so, a large one finishes. Run with `cargo bench -p vimbai_ledger_services --bench resource_consumption`.

#![forbid(unsafe_code)]

use vimbai_common::Money;
use vimbai_ledger_services::resource_management::budget::of;
use vimbai_ledger_services::resource_management::computation_budget::sum;

fn main() {
    let amounts: Vec<Money> = (0..1001)
        .map(|_| Money::parse("1").expect("an amount"))
        .collect();
    let started = std::time::Instant::now();
    let short = sum(&amounts, &mut of(500, 0));
    let whole = sum(&amounts, &mut of(2000, 0));
    let elapsed = started.elapsed();
    assert!(short.is_err());
    assert_eq!(
        whole.expect("a total"),
        Money::parse("1001").expect("an amount")
    );
    println!("the same 1,001 amounts under two budgets in {elapsed:?}; the small one stopped and said so, the large one finished");
}

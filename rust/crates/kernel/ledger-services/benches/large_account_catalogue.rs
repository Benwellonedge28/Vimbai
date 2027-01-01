//! What looking up a thousand and one accounts together costs, each answered in order. Run with `cargo bench -p vimbai_ledger_services --bench large_account_catalogue`.

#![forbid(unsafe_code)]

use std::collections::BTreeSet;
use vimbai_ledger_services::performance::batch_lookup::look_up;

fn main() {
    let chart: BTreeSet<String> = (0..1001).map(|n| format!("{}", 10_000 + n)).collect();
    let asked: Vec<String> = (0..1001)
        .map(|n| format!("{}", 10_000 + n))
        .chain(["missing".to_owned()])
        .collect();
    let asked: Vec<&str> = asked.iter().map(String::as_str).collect();
    let started = std::time::Instant::now();
    let found = look_up(&asked, &chart);
    let elapsed = started.elapsed();
    assert_eq!(found.iter().filter(|(_, held)| *held).count(), 1001);
    assert_eq!(found.last(), Some(&("missing", false)));
    println!("1,002 accounts looked up together in {elapsed:?}; each answered in the order asked");
}

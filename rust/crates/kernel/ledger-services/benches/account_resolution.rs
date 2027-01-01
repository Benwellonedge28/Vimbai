//! What looking an account up among a thousand and one that share a name costs, and that none is picked for being first. Run with `cargo bench -p vimbai_ledger_services --bench account_resolution`.

#![forbid(unsafe_code)]

use serde_json::json;
use vimbai_ledger_services::account_resolution::request::{ChartSnapshot, ResolutionRequest};
use vimbai_ledger_services::account_resolution::resolver::resolve;
use vimbai_ledger_services::account_resolution::result::Resolution;

fn main() {
    let accounts = (0..1001).map(|n| json!({"account_number": format!("{}", 5000 + n), "name": "Office costs", "account_type": "expense"})).collect();
    let chart = ChartSnapshot::complete(1, accounts);
    let started = std::time::Instant::now();
    let found = resolve(
        &chart,
        &ResolutionRequest::legacy_name("Office costs", "expense"),
    );
    let elapsed = started.elapsed();
    assert!(
        matches!(found, Resolution::Ambiguous(_)),
        "two accounts with the same name must not resolve to the first"
    );
    println!("1,001 accounts named alike searched in {elapsed:?}; none was picked for being first");
}

//! Two accounts called Fuel: the lookup says it cannot choose rather than taking the first. Run with `cargo run -p vimbai_ledger_services --example resolve_account`.

#![forbid(unsafe_code)]

use serde_json::json;
use vimbai_ledger_services::account_resolution::request::{ChartSnapshot, ResolutionRequest};
use vimbai_ledger_services::account_resolution::resolver::resolve;

fn main() {
    let chart = ChartSnapshot::complete(
        1,
        vec![
            json!({"account_number": "fuel", "name": "Fuel", "account_type": "expense"}),
            json!({"account_number": "fuel-van", "name": "Fuel", "account_type": "expense"}),
        ],
    );
    println!(
        "{:?}",
        resolve(&chart, &ResolutionRequest::legacy_name("Fuel", "expense"))
    );
}

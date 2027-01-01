//! A device's balance: what the ledger confirmed, and its own work still provisional until the ledger posts it. Run with `cargo run -p vimbai_ledger_services --example inspect_offline_financial_state`.

#![forbid(unsafe_code)]

use vimbai_common::Money;
use vimbai_ledger_services::offline_verification::local_balance::of;
use vimbai_ledger_services::offline_verification::pending_movements::Pending;
use vimbai_ledger_services::offline_verification::Confirmation;

fn main() {
    let pending = [Pending {
        operation: "o1".into(),
        account: "1000".into(),
        currency: "USD".into(),
        amount: Money::parse("5").expect("an amount"),
        status: Confirmation::AcceptedForSync,
    }];
    let balance = of(
        &Money::parse("100").expect("an amount"),
        &pending,
        "1000",
        "USD",
    );
    println!(
        "confirmed {}, provisional {}",
        balance.confirmed.to_every_place(),
        balance.provisional.to_every_place()
    );
}

//! Tracing a transaction whose operation has no ledger receipt: it stays pending. Run with `cargo run -p vimbai_ledger_services --example trace_transaction`.

#![forbid(unsafe_code)]

use vimbai_ledger_services::transaction_trace::journal_reference::posted;

fn main() {
    match posted("invoice-7", None) {
        Some(link) => println!("posted as {}", link.to),
        None => println!("invoice-7 has no receipt from the ledger, so it is pending, not posted"),
    }
}

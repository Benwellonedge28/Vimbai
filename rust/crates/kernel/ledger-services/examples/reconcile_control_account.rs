//! A control account of 30 against customers of 10 and 20, judged only when both were read. Run with `cargo run -p vimbai_ledger_services --example reconcile_control_account`.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use vimbai_common::Money;
use vimbai_ledger_services::foundation::completeness::Completeness;
use vimbai_ledger_services::subsidiary_ledgers::verification::balance::against_control;
use vimbai_ledger_services::subsidiary_ledgers::Member;

fn main() {
    let member = |id: &str, amount: &str| Member {
        id: id.into(),
        name: id.into(),
        control_account: "receivables".into(),
        balances: [("USD".to_owned(), Money::parse(amount).expect("an amount"))].into(),
    };
    let control: BTreeMap<String, Money> =
        [("USD".to_owned(), Money::parse("30").expect("an amount"))].into();
    let both = [member("alpha", "10"), member("beta", "20")];
    println!(
        "with both customers read: {:?}",
        against_control(&control, &both, &Completeness::Complete)["USD"]
    );
    println!(
        "with one of them missing: {:?}",
        against_control(&control, &both[..1], &Completeness::Partial)["USD"]
    );
}

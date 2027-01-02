//! Properties over many generated entries: every generated balanced entry passes; moving one line by the smallest unit, or dropping a
//! line, always fails; and checking never changes the entry.

#![forbid(unsafe_code)]

mod support;

use support::fixtures::sale;
use support::generators::ids;
use vimbai_common::Money;
use vimbai_ledger_core::invariants::double_entry::check_double_entry;

fn amount_from(id: &str) -> String {
    let digits: u64 = id.bytes().fold(0u64, |acc, b| {
        acc.wrapping_mul(31).wrapping_add(u64::from(b))
    }) % 100_000_000;
    format!("{}.{:06}", digits / 1_000_000 + 1, digits % 1_000_000)
}

#[test]
fn balanced_entries_pass_and_the_smallest_change_fails() {
    let smallest = Money::parse("0.000001").expect("an amount");
    for id in ids(2027, 200) {
        let entry = sale("b", &id, &format!("op-{id}"), &amount_from(&id));
        let before = entry.clone();
        assert!(check_double_entry(&entry).is_ok(), "{id}");
        assert_eq!(entry, before, "checking changed {id}");

        let mut nudged = entry.clone();
        nudged.lines[0].debit = nudged.lines[0].debit.plus(&smallest);
        assert!(check_double_entry(&nudged).is_err(), "{id} nudged");

        let mut short = entry.clone();
        short.lines.pop();
        assert!(check_double_entry(&short).is_err(), "{id} short");
    }
}

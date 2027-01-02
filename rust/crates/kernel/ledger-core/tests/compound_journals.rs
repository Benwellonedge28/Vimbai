//! Compound journals across the public face: a dollar group and a euro group that each balance are accepted together; a euro line with no
//! euro on the other side is refused, whatever the rate might be.

#![forbid(unsafe_code)]

mod support;

use support::fixtures::{line, sale};
use vimbai_ledger_core::journal::compound::check_compound;
use vimbai_ledger_core::model::line::Line;

fn euro(id: &str, account: &str, debit: &str, credit: &str) -> Line {
    let mut one = line(id, account, debit, credit);
    one.currency = "EUR".into();
    one
}

#[test]
fn two_balanced_currencies_pass_and_a_one_sided_euro_line_is_refused() {
    let mut both = sale("b", "e1", "op-1", "10");
    both.lines = vec![
        line("1", "cash", "10", "0"),
        line("2", "sales", "0", "10"),
        euro("3", "cash-eur", "9", "0"),
        euro("4", "sales", "0", "9"),
    ];
    assert!(check_compound(&both).is_ok());
    let mut one_sided = both.clone();
    one_sided.lines = vec![line("1", "cash", "10", "0"), euro("2", "sales", "0", "10")];
    assert!(check_compound(&one_sided).is_err());
}

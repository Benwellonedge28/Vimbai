//! Assertions the integration tests share: two totals are only compared when they are for the same Book.

use vimbai_common::Money;
use vimbai_ledger_core::foundation::scope::LedgerScope;

pub fn same_total_in_same_book(a: (&LedgerScope, &Money), b: (&LedgerScope, &Money)) -> bool {
    a.0 == b.0 && a.1 == b.1
}

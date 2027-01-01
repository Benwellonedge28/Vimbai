//! Made-up entries for the integration tests, each built for one Book and one fixture version, so two fixtures that print alike are
//! still told apart by their Book and version.

use std::collections::BTreeMap;

use vimbai_common::temporal::read_date;
use vimbai_common::Money;
use vimbai_ledger_core::foundation::identifiers::{
    AccountId, BookId, EntryId, LineId, OperationId,
};
use vimbai_ledger_core::foundation::scope::LedgerScope;
use vimbai_ledger_core::model::entry::Entry;
use vimbai_ledger_core::model::line::Line;

pub const FIXTURE_VERSION: u32 = 1;

pub fn scope(book: &str) -> LedgerScope {
    LedgerScope::book(BookId::new(book).expect("a Book"))
}

pub fn line(id: &str, account: &str, debit: &str, credit: &str) -> Line {
    Line {
        id: LineId::new(id).expect("a line"),
        account: AccountId::new(account).expect("an account"),
        debit: Money::parse(debit).expect("an amount"),
        credit: Money::parse(credit).expect("an amount"),
        currency: "USD".to_owned(),
        description: None,
        dimensions: BTreeMap::new(),
    }
}

/// A sale of `amount` in `book`, under operation `operation`.
pub fn sale(book: &str, id: &str, operation: &str, amount: &str) -> Entry {
    Entry {
        id: EntryId::new(id).expect("an entry"),
        operation: OperationId::new(operation).expect("an operation"),
        scope: scope(book),
        effective: Some(read_date("2027-01-01").expect("a day")),
        recorded_at: "2027-01-01T09:00:00Z".to_owned(),
        description: Some("Sale".to_owned()),
        reference: None,
        source_module: "accounting".to_owned(),
        status: "posted".to_owned(),
        reverses: None,
        policy_revision: 1,
        lines: vec![
            line("1", "cash", amount, "0"),
            line("2", "sales", "0", amount),
        ],
    }
}

//! What validating a thousand and one journals at once costs. Run with `cargo bench -p vimbai-ledger-core --bench batch_validation`. Every
//! balanced journal passes on its own, and one short journal among them fails on its own.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;

use vimbai_common::temporal::read_date;
use vimbai_common::Money;
use vimbai_ledger_core::foundation::identifiers::{
    AccountId, BookId, EntryId, LineId, OperationId,
};
use vimbai_ledger_core::foundation::scope::LedgerScope;
use vimbai_ledger_core::model::entry::Entry;
use vimbai_ledger_core::model::line::Line;

fn line(id: &str, account: &str, debit: &str, credit: &str) -> Line {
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

fn entry(id: &str, lines: Vec<Line>) -> Entry {
    Entry {
        id: EntryId::new(id).expect("an entry"),
        operation: OperationId::new(&format!("op-{id}")).expect("an operation"),
        scope: LedgerScope::book(BookId::new("b").expect("a Book")),
        effective: Some(read_date("2027-01-01").expect("a day")),
        recorded_at: "2027-01-01T09:00:00Z".to_owned(),
        description: None,
        reference: None,
        source_module: "ledger-core".to_owned(),
        status: "posted".to_owned(),
        reverses: None,
        policy_revision: 1,
        lines,
    }
}

fn main() {
    use vimbai_common::validation::{WorkBudget, WorkCost};
    use vimbai_ledger_core::performance::batch_validation::validate_many;
    use vimbai_ledger_core::resource_management::validation_cost::CheckOutcome;
    let mut all: Vec<Entry> = (0..1001)
        .map(|n| {
            entry(
                &format!("e{n}"),
                vec![
                    line("1", "cash", "7.25", "0"),
                    line("2", "sales", "0", "7.25"),
                ],
            )
        })
        .collect();
    all[500] = entry(
        "short",
        vec![
            line("1", "cash", "7.25", "0"),
            line("2", "sales", "0", "7.24"),
        ],
    );
    let mut budget = WorkBudget::new(WorkCost {
        work: u64::MAX / 2,
        bytes: u64::MAX / 2,
    });
    let started = std::time::Instant::now();
    let results = validate_many(
        &all,
        WorkCost {
            work: 10,
            bytes: 10,
        },
        &mut budget,
    );
    let elapsed = started.elapsed();
    let failed: Vec<usize> = results
        .iter()
        .enumerate()
        .filter(|(_, one)| **one != CheckOutcome::Passed)
        .map(|(at, _)| at)
        .collect();
    assert_eq!(failed, vec![500]);
    println!("1,001 journals validated in {elapsed:?}; only the short one failed");
}

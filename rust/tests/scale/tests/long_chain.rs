#![forbid(unsafe_code)]
//! A long format 1 history: twenty thousand entries posted through the ledger's one door link, verify, and a change anywhere is found;
//! and balances kept at a point in that history move forward with only the entries after it.

use std::collections::BTreeMap;

use vimbai_common::temporal::read_date;
use vimbai_common::validation::{WorkBudget, WorkCost};
use vimbai_common::Money;
use vimbai_ledger_core::foundation::errors::LedgerError;
use vimbai_ledger_core::foundation::identifiers::{
    AccountId, BookId, EntryId, LineId, OperationId,
};
use vimbai_ledger_core::foundation::scope::LedgerScope;
use vimbai_ledger_core::integrity::genesis::genesis;
use vimbai_ledger_core::integrity::hash_chains::{verify_chain, Committed};
use vimbai_ledger_core::model::entry::Entry;
use vimbai_ledger_core::model::line::Line;
use vimbai_ledger_core::posting::{validate_posting, PostingOutcome};

fn budget() -> WorkBudget {
    WorkBudget::new(WorkCost {
        work: 100_000_000,
        bytes: 1_000_000_000,
    })
}

fn book() -> LedgerScope {
    LedgerScope::book(BookId::new("book-1").expect("a Book"))
}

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

fn entry(number: usize, amount: &str) -> Entry {
    Entry {
        id: EntryId::new(&format!("e{number}")).expect("an entry"),
        operation: OperationId::new(&format!("op-{number}")).expect("an operation"),
        scope: book(),
        effective: Some(read_date("2027-01-01").expect("a day")),
        recorded_at: "2027-01-01T09:00:00Z".to_owned(),
        description: Some(format!("sale {number}")),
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

/// Posts each entry through the door, keeping what it says to write.
fn post(
    entries: Vec<Entry>,
    budget: &mut WorkBudget,
) -> Result<Vec<(Entry, Committed)>, LedgerError> {
    let mut held: Vec<(Entry, Committed)> = Vec::new();
    let mut plain: Vec<Entry> = Vec::new();
    for one in entries {
        let head = match held.last() {
            Some((_, last)) => last.digest,
            None => genesis(&book(), budget)?,
        };
        if let PostingOutcome::Post(intent) = validate_posting(&book(), one, &plain, head, budget)?
        {
            plain.push(intent.entry().clone());
            held.push((intent.entry().clone(), intent.commitment().clone()));
        }
    }
    Ok(held)
}

#[test]
fn twenty_thousand_entries_link_verify_and_a_change_deep_inside_is_found() {
    let budget = &mut budget();
    let mut history = post(
        (1..=20_000)
            .map(|n| entry(n, "98765432109876543210.654321"))
            .collect(),
        budget,
    )
    .expect("posted");
    let verified = verify_chain(&book(), &history, budget)
        .expect("verified")
        .expect("a head");
    assert_eq!(verified.entries, 20_000);
    history[17_321].0.reference = Some("edited".to_owned());
    assert!(matches!(
        verify_chain(&book(), &history, budget),
        Err(LedgerError::ChainBroken {
            sequence: 17_322,
            ..
        })
    ));
}

#[test]
fn balances_kept_near_the_end_move_forward_with_only_the_last_entries() {
    use vimbai_ledger_core::balance_integrity::{advance, snapshot, verify_snapshot};
    let budget = &mut budget();
    let history =
        post((1..=20_000).map(|n| entry(n, "1.000001")).collect(), budget).expect("posted");
    let kept = snapshot(&book(), &history[..19_990]).expect("kept");
    let moved = advance(kept, &history[19_990..]).expect("moved");
    assert_eq!(moved.covered().len(), 20_000);
    verify_snapshot(&moved, &history).expect("the kept balances are the entries' sum");
    let cash = moved
        .balances()
        .iter()
        .find(|(key, _)| key.account.as_str() == "cash")
        .map(|(_, amount)| amount.to_fixed(6));
    assert_eq!(cash.as_deref(), Some("20000.020000"));
}

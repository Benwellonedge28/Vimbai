#![forbid(unsafe_code)]
//! The ledger's one door to posting, from outside the kernel: an unbalanced entry, a changed entry and a repeated entry are each
//! refused or caught, and a thousand entries link and verify.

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
fn an_unbalanced_entry_is_refused_and_nothing_is_written() {
    let budget = &mut budget();
    let mut lopsided = entry(1, "25.00");
    lopsided.lines[1].credit = Money::parse("24.99").expect("an amount");
    assert!(matches!(
        post(vec![lopsided], budget),
        Err(LedgerError::Unbalanced { .. })
    ));
    let mut long = entry(2, "0.0000001");
    long.lines[1].credit = Money::parse("0.0000001").expect("an amount");
    assert!(matches!(
        post(vec![long], budget),
        Err(LedgerError::TooManyPlaces { .. })
    ));
}

#[test]
fn a_changed_entry_is_caught_where_it_changed() {
    let budget = &mut budget();
    let mut history = post((1..=5).map(|n| entry(n, "10.00")).collect(), budget).expect("posted");
    history[3].0.lines[0].debit = Money::parse("10.01").expect("an amount");
    assert!(matches!(
        verify_chain(&book(), &history, budget),
        Err(LedgerError::ChainBroken { sequence: 4, .. })
    ));
}

#[test]
fn a_repeated_entry_is_posted_once() {
    let budget = &mut budget();
    let history = post(
        vec![entry(1, "10.00"), entry(1, "10.00"), entry(2, "5.00")],
        budget,
    )
    .expect("posted");
    assert_eq!(history.len(), 2);
    let mut rival = entry(1, "11.00");
    rival.description = Some("sale 1".to_owned());
    assert!(matches!(
        post(vec![entry(1, "10.00"), rival], budget),
        Err(LedgerError::ConflictingRepeat { .. })
    ));
}

#[test]
fn a_thousand_entries_link_and_verify() {
    let budget = &mut budget();
    let history = post(
        (1..=1000)
            .map(|n| entry(n, "123456789012345678.123456"))
            .collect(),
        budget,
    )
    .expect("posted");
    let verified = verify_chain(&book(), &history, budget)
        .expect("verified")
        .expect("a head");
    assert_eq!((verified.entries, verified.head.sequence), (1000, 1000));
}

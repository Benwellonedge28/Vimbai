//! The rebuilt kernel's rules, each on made-up entries.

use std::collections::BTreeMap;

use vimbai_common::temporal::read_date;
use vimbai_common::validation::{WorkBudget, WorkCost};
use vimbai_common::Money;

use crate::canonicalisation::journal_encoding::encode_journal;
use crate::canonicalisation::FormatVersion;
use crate::corrections::reversal::check_full_reversal;
use crate::foundation::errors::LedgerError;
use crate::foundation::identifiers::{AccountId, BookId, EntryId, LineId, OperationId};
use crate::foundation::scope::LedgerScope;
use crate::integrity::genesis::genesis;
use crate::integrity::hash_chains::{verify_chain, Committed};
use crate::integrity::Digest;
use crate::invariants::double_entry::check_double_entry;
use crate::model::entry::Entry;
use crate::model::line::Line;
use crate::posting::{validate_posting, PostingOutcome};

pub(crate) fn budget() -> WorkBudget {
    WorkBudget::new(WorkCost {
        work: 10_000_000,
        bytes: 100_000_000,
    })
}

pub(crate) fn scope(book: &str) -> LedgerScope {
    LedgerScope::book(BookId::new(book).expect("a Book"))
}

pub(crate) fn line(id: &str, account: &str, debit: &str, credit: &str) -> Line {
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

pub(crate) fn entry(book: &str, id: &str, lines: Vec<Line>) -> Entry {
    Entry {
        id: EntryId::new(id).expect("an entry"),
        operation: OperationId::new(&format!("op-{id}")).expect("an operation"),
        scope: scope(book),
        effective: Some(read_date("2027-01-01").expect("a day")),
        recorded_at: "2027-01-01T09:00:00Z".to_owned(),
        description: Some("Groceries".to_owned()),
        reference: None,
        source_module: "accounting".to_owned(),
        status: "posted".to_owned(),
        reverses: None,
        policy_revision: 1,
        lines,
    }
}

fn sale(book: &str, id: &str) -> Entry {
    entry(
        book,
        id,
        vec![
            line("1", "cash", "25.00", "0"),
            line("2", "sales", "0", "25.00"),
        ],
    )
}

#[test]
fn an_entry_balances_in_each_currency_within_six_places_or_is_refused() {
    assert!(check_double_entry(&sale("b", "e1")).is_ok());
    let unbalanced = entry(
        "b",
        "e2",
        vec![
            line("1", "cash", "25.00", "0"),
            line("2", "sales", "0", "24.99"),
        ],
    );
    assert_eq!(
        check_double_entry(&unbalanced),
        Err(LedgerError::Unbalanced {
            currency: "USD".to_owned()
        })
    );
    let mut two_currencies = sale("b", "e3");
    two_currencies.lines[1].currency = "EUR".to_owned();
    assert!(matches!(
        check_double_entry(&two_currencies),
        Err(LedgerError::Unbalanced { .. })
    ));
    let seventh = entry(
        "b",
        "e4",
        vec![
            line("1", "cash", "1.0000001", "0"),
            line("2", "sales", "0", "1.0000001"),
        ],
    );
    assert_eq!(
        check_double_entry(&seventh),
        Err(LedgerError::TooManyPlaces { line: 1 })
    );
    let both = entry(
        "b",
        "e5",
        vec![line("1", "cash", "5", "5"), line("2", "sales", "0", "0")],
    );
    assert_eq!(
        check_double_entry(&both),
        Err(LedgerError::LineNotSingleSided { line: 1 })
    );
    let negative = entry(
        "b",
        "e6",
        vec![line("1", "cash", "-5", "0"), line("2", "sales", "0", "-5")],
    );
    assert_eq!(
        check_double_entry(&negative),
        Err(LedgerError::NegativeAmount { line: 1 })
    );
    assert_eq!(
        check_double_entry(&entry("b", "e7", vec![line("1", "cash", "0", "0")])),
        Err(LedgerError::TooFewLines)
    );
}

#[test]
fn the_same_facts_give_the_same_bytes_and_different_facts_different_bytes() {
    let budget = &mut budget();
    let zero = [0u8; 32];
    let encode = |one: &Entry, budget: &mut WorkBudget| {
        encode_journal(one, 1, &zero, budget)
            .expect("bytes")
            .bytes()
            .to_vec()
    };
    let first = sale("b", "e1");
    let mut padded = first.clone();
    padded.lines[0].debit = Money::parse("25.000000").expect("an amount");
    assert_eq!(encode(&first, budget), encode(&padded, budget));
    let mut swapped = first.clone();
    swapped.lines.swap(0, 1);
    assert_ne!(encode(&first, budget), encode(&swapped, budget));
    let split = entry(
        "b",
        "e1",
        vec![
            line("1", "cash", "12.50", "0"),
            line("2", "cash", "12.50", "0"),
            line("3", "sales", "0", "25"),
        ],
    );
    assert_ne!(encode(&first, budget), encode(&split, budget));
    let mut empty = first.clone();
    empty.description = Some(String::new());
    let mut absent = first.clone();
    absent.description = None;
    assert_ne!(encode(&empty, budget), encode(&absent, budget));
    assert_ne!(
        encode(&first, budget),
        encode(&sale("another", "e1"), budget)
    );
    assert_eq!(
        FormatVersion::read("99"),
        Err(LedgerError::UnsupportedVersion("99".to_owned()))
    );
    let tiny = &mut WorkBudget::new(WorkCost { work: 3, bytes: 30 });
    assert_eq!(
        encode_journal(&first, 1, &zero, tiny),
        Err(LedgerError::BudgetExhausted)
    );
}

fn post_all(book: &LedgerScope, entries: Vec<Entry>) -> Vec<(Entry, Committed)> {
    let budget = &mut budget();
    let mut held: Vec<(Entry, Committed)> = Vec::new();
    for one in entries {
        let head: Digest = held.last().map_or_else(
            || genesis(book, budget).expect("a genesis"),
            |(_, c)| c.digest,
        );
        let plain: Vec<Entry> = held.iter().map(|(e, _)| e.clone()).collect();
        match validate_posting(book, one, &plain, head, budget).expect("posted") {
            PostingOutcome::Post(intent) => {
                held.push((intent.entry().clone(), intent.commitment().clone()))
            }
            PostingOutcome::AlreadyPosted(_) => {}
        }
    }
    held
}

#[test]
fn a_changed_entry_breaks_the_chain_where_it_changed() {
    let book = scope("b");
    let history = post_all(
        &book,
        vec![sale("b", "e1"), sale("b", "e2"), sale("b", "e3")],
    );
    let budget = &mut budget();
    assert_eq!(
        verify_chain(&book, &history, budget)
            .expect("verified")
            .map(|one| one.entries),
        Some(3)
    );
    let mut changed = history.clone();
    changed[1].0.lines[0].account = AccountId::new("bank").expect("an account");
    assert!(matches!(
        verify_chain(&book, &changed, budget),
        Err(LedgerError::ChainBroken { sequence: 2, .. })
    ));
    let mut missing = history.clone();
    missing.remove(1);
    assert!(matches!(
        verify_chain(&book, &missing, budget),
        Err(LedgerError::ChainBroken { sequence: 2, .. })
    ));
    assert!(verify_chain(&scope("other"), &history, budget).is_err());
    assert_ne!(
        genesis(&book, budget).expect("a genesis"),
        genesis(&scope("other"), budget).expect("a genesis")
    );
}

#[test]
fn a_repeated_operation_posts_once_and_other_content_under_it_is_refused() {
    let book = scope("b");
    let history = post_all(&book, vec![sale("b", "e1")]);
    let held: Vec<Entry> = history.iter().map(|(e, _)| e.clone()).collect();
    let head = history[0].1.digest;
    let budget = &mut budget();
    assert_eq!(
        validate_posting(&book, sale("b", "e1"), &held, head, budget),
        Ok(PostingOutcome::AlreadyPosted(
            EntryId::new("e1").expect("an entry")
        ))
    );
    let mut other = sale("b", "e1");
    other.lines[0].debit = Money::parse("26").expect("an amount");
    other.lines[1].credit = Money::parse("26").expect("an amount");
    assert!(matches!(
        validate_posting(&book, other, &held, head, budget),
        Err(LedgerError::ConflictingRepeat { .. })
    ));
    let mut reused_id = sale("b", "e1");
    reused_id.operation = OperationId::new("op-new").expect("an operation");
    assert!(matches!(
        validate_posting(&book, reused_id, &held, head, budget),
        Err(LedgerError::DuplicateEntry { .. })
    ));
    assert!(matches!(
        validate_posting(&book, sale("x", "e9"), &held, head, budget),
        Err(LedgerError::ScopeMismatch { .. })
    ));
}

#[test]
fn a_reversal_is_the_whole_mirror_once_and_never_a_part() {
    let original = sale("b", "e1");
    let held = vec![original.clone()];
    let mut reversal = entry(
        "b",
        "r1",
        vec![
            line("1", "cash", "0", "25.00"),
            line("2", "sales", "25.00", "0"),
        ],
    );
    reversal.reverses = Some(original.id.clone());
    assert!(check_full_reversal(&reversal, &held).is_ok());
    let mut part = entry(
        "b",
        "r2",
        vec![
            line("1", "cash", "0", "10.00"),
            line("2", "sales", "10.00", "0"),
        ],
    );
    part.reverses = Some(original.id.clone());
    assert_eq!(
        check_full_reversal(&part, &held),
        Err(LedgerError::PartialReversalUnsupported)
    );
    let mut other_account = reversal.clone();
    other_account.lines[1].account = AccountId::new("other-income").expect("an account");
    assert!(matches!(
        check_full_reversal(&other_account, &held),
        Err(LedgerError::ReversalMismatch(_))
    ));
    let mut other_currency = reversal.clone();
    other_currency.lines[0].currency = "EUR".to_owned();
    other_currency.lines[1].currency = "EUR".to_owned();
    assert!(check_full_reversal(&other_currency, &held).is_err());
    let mut tagged = reversal.clone();
    tagged.lines[0]
        .dimensions
        .insert("department".to_owned(), "shop".to_owned());
    assert!(matches!(
        check_full_reversal(&tagged, &held),
        Err(LedgerError::ReversalMismatch(_))
    ));
    let twice = vec![original.clone(), reversal.clone()];
    let mut second = reversal.clone();
    second.id = EntryId::new("r3").expect("an entry");
    assert!(matches!(
        check_full_reversal(&second, &twice),
        Err(LedgerError::AlreadyReversed { .. })
    ));
    let mut elsewhere = reversal.clone();
    elsewhere.scope = scope("other");
    assert!(matches!(
        check_full_reversal(&elsewhere, &held),
        Err(LedgerError::ScopeMismatch { .. })
    ));
    let mut unknown = reversal;
    unknown.reverses = Some(EntryId::new("e404").expect("an entry"));
    assert!(matches!(
        check_full_reversal(&unknown, &held),
        Err(LedgerError::UnknownOriginal { .. })
    ));
}

#[test]
fn kept_balances_move_forward_with_only_the_new_entries_and_are_checked_against_the_entries() {
    use crate::balance_integrity::{advance, snapshot, verify_snapshot, BalanceKey};
    let book = scope("b");
    let history = post_all(
        &book,
        (1..=6).map(|n| sale("b", &format!("e{n}"))).collect(),
    );
    let early = snapshot(&book, &history[..4]).expect("a snapshot");
    let moved = advance(early.clone(), &history[4..]).expect("moved");
    assert_eq!(moved, snapshot(&book, &history).expect("a snapshot"));
    let cash = BalanceKey {
        account: AccountId::new("cash").expect("an account"),
        currency: "USD".to_owned(),
    };
    assert_eq!(
        moved.balances().get(&cash).map(|one| one.to_fixed(2)),
        Some("150.00".to_owned())
    );
    assert!(verify_snapshot(&moved, &history).is_ok());
    assert!(matches!(
        advance(early.clone(), &history[5..]),
        Err(LedgerError::IncomparableCut)
    ));
    let mut changed = history.clone();
    changed[2].0.lines[0].debit = Money::parse("26.00").expect("an amount");
    changed[2].0.lines[1].credit = Money::parse("26.00").expect("an amount");
    assert!(matches!(
        verify_snapshot(&moved, &changed),
        Err(LedgerError::BalanceDiscrepancy { .. })
    ));
    let mut renamed = history.clone();
    renamed[2].0.id = EntryId::new("other").expect("an entry");
    assert_eq!(
        verify_snapshot(&moved, &renamed),
        Err(LedgerError::CoverageMismatch)
    );
    assert!(matches!(
        verify_snapshot(&early, &history),
        Err(LedgerError::IncomparableCut)
    ));
}

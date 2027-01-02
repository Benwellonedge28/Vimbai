//! A snapshot of the balances at a place in a Book's history: which entries it covers, the commitment of the last, and the balances.
//! It is made only from linked, committed entries, and moved forward only by entries that follow its last one.

use std::collections::BTreeSet;

use crate::balance_integrity::running_balance::{add_entries, Balances};
use crate::foundation::errors::LedgerError;
use crate::foundation::identifiers::EntryId;
use crate::foundation::scope::LedgerScope;
use crate::integrity::hash_chains::Committed;
use crate::integrity::Digest;
use crate::model::entry::Entry;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BalanceSnapshot {
    scope: LedgerScope,
    head: Option<Digest>,
    covered: BTreeSet<EntryId>,
    balances: Balances,
}

impl BalanceSnapshot {
    pub fn scope(&self) -> &LedgerScope {
        &self.scope
    }

    /// The commitment of the last entry covered; none for an empty Book.
    pub fn head(&self) -> Option<Digest> {
        self.head
    }

    pub fn covered(&self) -> &BTreeSet<EntryId> {
        &self.covered
    }

    pub fn balances(&self) -> &Balances {
        &self.balances
    }
}

fn take(
    mut into: BalanceSnapshot,
    entries: &[(Entry, Committed)],
) -> Result<BalanceSnapshot, LedgerError> {
    for (entry, committed) in entries {
        into.scope.require(&entry.scope)?;
        if let Some(head) = into.head {
            if committed.predecessor != head {
                return Err(LedgerError::IncomparableCut);
            }
        }
        if !into.covered.insert(entry.id.clone()) {
            return Err(LedgerError::DuplicateEntry {
                entry: entry.id.to_string(),
            });
        }
        add_entries(&mut into.balances, std::iter::once(entry));
        into.head = Some(committed.digest);
    }
    Ok(into)
}

/// The balances after every entry given, which must follow one another.
pub fn snapshot(
    scope: &LedgerScope,
    history: &[(Entry, Committed)],
) -> Result<BalanceSnapshot, LedgerError> {
    take(
        BalanceSnapshot {
            scope: scope.clone(),
            head: None,
            covered: BTreeSet::new(),
            balances: Balances::new(),
        },
        history,
    )
}

/// The same snapshot moved forward by the entries after its last one, reading nothing before them.
pub fn advance(
    snapshot: BalanceSnapshot,
    newer: &[(Entry, Committed)],
) -> Result<BalanceSnapshot, LedgerError> {
    if let (Some(head), Some((_, first))) = (snapshot.head, newer.first()) {
        if first.predecessor != head {
            return Err(LedgerError::IncomparableCut);
        }
    }
    take(snapshot, newer)
}

//! Walking a Book's format 1 history from its genesis: each entry is re-encoded from its facts and must give the digest stored, name the
//! digest before it, and follow it by one. A changed line, a missing entry, a repeat or a fork breaks the walk where it happens.

use vimbai_common::validation::WorkBudget;

use crate::foundation::errors::LedgerError;
use crate::foundation::scope::LedgerScope;
use crate::integrity::genesis::genesis;
use crate::integrity::hash_chains::entry_commitment::{commit_entry, Committed};
use crate::model::entry::Entry;

/// What a walk proved: the entries supplied are linked and unchanged from the first to the last. Whether any were left off the end
/// needs a trusted checkpoint, which this does not claim.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChainVerified {
    pub entries: u64,
    pub head: Committed,
}

pub fn verify_chain(
    scope: &LedgerScope,
    history: &[(Entry, Committed)],
    budget: &mut WorkBudget,
) -> Result<Option<ChainVerified>, LedgerError> {
    let mut before = genesis(scope, budget)?;
    let mut last: Option<Committed> = None;
    for (at, (entry, stored)) in history.iter().enumerate() {
        let sequence = at as u64 + 1;
        let broken = |why: &str| LedgerError::ChainBroken {
            sequence,
            why: why.to_owned(),
        };
        scope.require(&entry.scope)?;
        if stored.sequence != sequence {
            return Err(broken("the sequence skips or repeats"));
        }
        if stored.predecessor != before {
            return Err(broken("it does not follow the entry before it"));
        }
        let again = commit_entry(entry, sequence, before, budget)?;
        if again.digest != stored.digest {
            return Err(broken(
                "its facts no longer give the digest stored; something in it changed",
            ));
        }
        before = stored.digest;
        last = Some(stored.clone());
    }
    Ok(last.map(|head| ChainVerified {
        entries: history.len() as u64,
        head,
    }))
}

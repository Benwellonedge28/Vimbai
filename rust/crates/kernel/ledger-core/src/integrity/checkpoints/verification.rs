//! The four checks together: the checkpoint is this Book's, the history reaches its position, it holds its commitment there, and
//! whether anything independent vouches for it. Entries after the checkpoint are never covered by it, and the result says so.

use vimbai_common::validation::WorkBudget;

use crate::foundation::errors::LedgerError;
use crate::foundation::scope::LedgerScope;
use crate::integrity::checkpoints::history_binding::holds;
use crate::integrity::checkpoints::model::Checkpoint;
use crate::integrity::checkpoints::sequence_binding::reaches;
use crate::integrity::checkpoints::trusted_reference::{KeyStatus, TrustReference};
use crate::integrity::digest::Digest;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckpointResult {
    /// The history holds a checkpoint an independent source vouches for, up to `covered`. `not_covered` entries came after it.
    MatchesTrusted {
        covered: u64,
        not_covered: u64,
        key_at_signing: KeyStatus,
        key_now: KeyStatus,
    },
    /// It matches, but nothing shows the checkpoint came from an independent source. This proves nothing about replacement.
    MatchesUntrusted { covered: u64, not_covered: u64 },
    /// The history ends before the checkpoint: entries are missing.
    HistoryTooShort { held: u64, needed: u64 },
    /// The same position holds a different commitment: the history or the checkpoint was replaced.
    Conflict { sequence: u64 },
}

/// `history` is the Book's commitments in order, the first at position 1, as a verified walk of the chain gives them.
pub fn verify_checkpoint(
    book: &LedgerScope,
    checkpoint: &Checkpoint,
    trust: Option<&TrustReference>,
    history: &[Digest],
    budget: &mut WorkBudget,
) -> Result<CheckpointResult, LedgerError> {
    book.require(&checkpoint.scope)?;
    let own = checkpoint.digest(budget)?;
    if let Some(signature) = trust.and_then(|one| one.signature.as_ref()) {
        if !signature.binds(&own) {
            return Err(LedgerError::SignatureNotOverThisCheckpoint);
        }
    }
    let length = history.len() as u64;
    if let Err(held) = reaches(checkpoint, length) {
        return Ok(CheckpointResult::HistoryTooShort {
            held,
            needed: checkpoint.sequence,
        });
    }
    if !holds(checkpoint, history) {
        return Ok(CheckpointResult::Conflict {
            sequence: checkpoint.sequence,
        });
    }
    let covered = checkpoint.sequence;
    let not_covered = length - covered;
    Ok(match trust {
        Some(reference)
            if reference.kept_apart
                && reference.signature.is_some()
                && reference.key_at_signing == KeyStatus::Valid =>
        {
            CheckpointResult::MatchesTrusted {
                covered,
                not_covered,
                key_at_signing: reference.key_at_signing,
                key_now: reference.key_now,
            }
        }
        _ => CheckpointResult::MatchesUntrusted {
            covered,
            not_covered,
        },
    })
}

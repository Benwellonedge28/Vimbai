//! CHK-01 to CHK-07: a checkpoint catches a shortened or rebuilt history, never lends trust to one an attacker made, and states what it
//! does not cover.

use crate::foundation::errors::LedgerError;
use crate::integrity::checkpoints::{
    verify_checkpoint, Checkpoint, CheckpointResult, KeyStatus, SignatureEvidence, TrustReference,
};
use crate::integrity::digest::Digest;
use crate::integrity::genesis::genesis;
use crate::integrity::hash_chains::commit_entry;
use crate::tests::{budget, entry, line, scope};

/// A Book's history of `count` sales, the amount of sale `changed` (from 1) replaced, as commitments in order.
fn history(book: &str, count: u64, changed: Option<(u64, &str)>) -> Vec<Digest> {
    let mut work = budget();
    let mut before = genesis(&scope(book), &mut work).expect("a genesis");
    let mut out = Vec::new();
    for at in 1..=count {
        let amount = match changed {
            Some((which, said)) if which == at => said,
            _ => "25.00",
        };
        let one = entry(
            book,
            &format!("e{at}"),
            vec![
                line("1", "cash", amount, "0"),
                line("2", "sales", "0", amount),
            ],
        );
        let committed = commit_entry(&one, at, before, &mut work).expect("a commitment");
        before = committed.digest;
        out.push(committed.digest);
    }
    out
}

fn checkpoint(book: &str, at: u64, of: &[Digest]) -> Checkpoint {
    Checkpoint {
        scope: scope(book),
        sequence: at,
        head: of[(at - 1) as usize],
    }
}

fn kept_apart(over: &Checkpoint, now: KeyStatus) -> TrustReference {
    TrustReference {
        issuer: "the notary".to_owned(),
        kept_apart: true,
        signature: Some(SignatureEvidence {
            over: over.digest(&mut budget()).expect("a digest"),
            key: "notary-2027".to_owned(),
            checked_by: "security".to_owned(),
        }),
        key_at_signing: KeyStatus::Valid,
        key_now: now,
    }
}

fn check(
    book: &str,
    marker: &Checkpoint,
    trust: Option<&TrustReference>,
    history: &[Digest],
) -> Result<CheckpointResult, LedgerError> {
    verify_checkpoint(&scope(book), marker, trust, history, &mut budget())
}

#[test]
fn chk_01_a_history_missing_its_last_entries_is_found_short() {
    let full = history("b", 30, None);
    let marker = checkpoint("b", 30, &full);
    let trust = kept_apart(&marker, KeyStatus::Valid);
    assert_eq!(
        check("b", &marker, Some(&trust), &full[..20]).unwrap(),
        CheckpointResult::HistoryTooShort {
            held: 20,
            needed: 30
        }
    );
}

#[test]
fn chk_02_and_03_a_rebuilt_history_conflicts_and_a_checkpoint_the_rebuilder_made_is_never_trusted()
{
    let real = history("b", 10, None);
    let marker = checkpoint("b", 10, &real);
    let trust = kept_apart(&marker, KeyStatus::Valid);
    let rebuilt = history("b", 10, Some((4, "2500.00")));
    assert_eq!(
        check("b", &marker, Some(&trust), &rebuilt).unwrap(),
        CheckpointResult::Conflict { sequence: 10 }
    );
    // the attacker's own checkpoint over the rebuilt chain matches it, but is stored beside it and vouched for by nothing independent
    let forged = checkpoint("b", 10, &rebuilt);
    assert_eq!(
        check("b", &forged, None, &rebuilt).unwrap(),
        CheckpointResult::MatchesUntrusted {
            covered: 10,
            not_covered: 0
        }
    );
    let beside = TrustReference {
        kept_apart: false,
        ..kept_apart(&forged, KeyStatus::Valid)
    };
    assert!(matches!(
        check("b", &forged, Some(&beside), &rebuilt).unwrap(),
        CheckpointResult::MatchesUntrusted { .. }
    ));
}

#[test]
fn chk_04_a_checkpoint_of_another_book_is_refused() {
    let other = history("other", 5, None);
    let marker = checkpoint("other", 5, &other);
    assert!(matches!(
        check("b", &marker, None, &history("b", 5, None)),
        Err(LedgerError::ScopeMismatch { .. })
    ));
}

#[test]
fn chk_05_a_valid_signature_over_other_bytes_is_refused() {
    let full = history("b", 5, None);
    let marker = checkpoint("b", 5, &full);
    let elsewhere = checkpoint("b", 4, &full);
    let trust = kept_apart(&elsewhere, KeyStatus::Valid);
    assert_eq!(
        check("b", &marker, Some(&trust), &full),
        Err(LedgerError::SignatureNotOverThisCheckpoint)
    );
    // a journal commitment is not a checkpoint digest, even with the same position and head
    let journal_digest = marker.head;
    assert_ne!(marker.digest(&mut budget()).unwrap(), journal_digest);
}

#[test]
fn chk_06_entries_after_the_checkpoint_match_but_are_reported_as_not_covered() {
    let full = history("b", 12, None);
    let marker = checkpoint("b", 9, &full);
    let trust = kept_apart(&marker, KeyStatus::Valid);
    assert_eq!(
        check("b", &marker, Some(&trust), &full).unwrap(),
        CheckpointResult::MatchesTrusted {
            covered: 9,
            not_covered: 3,
            key_at_signing: KeyStatus::Valid,
            key_now: KeyStatus::Valid,
        }
    );
}

#[test]
fn chk_07_a_key_revoked_after_signing_reports_both_states() {
    let full = history("b", 6, None);
    let marker = checkpoint("b", 6, &full);
    let trust = kept_apart(&marker, KeyStatus::Revoked);
    assert_eq!(
        check("b", &marker, Some(&trust), &full).unwrap(),
        CheckpointResult::MatchesTrusted {
            covered: 6,
            not_covered: 0,
            key_at_signing: KeyStatus::Valid,
            key_now: KeyStatus::Revoked,
        }
    );
    // a key already revoked when it signed lends no trust
    let mut late = kept_apart(&marker, KeyStatus::Revoked);
    late.key_at_signing = KeyStatus::Revoked;
    assert!(matches!(
        check("b", &marker, Some(&late), &full).unwrap(),
        CheckpointResult::MatchesUntrusted { .. }
    ));
}

#[test]
fn a_checkpoint_at_position_zero_is_not_a_checkpoint() {
    let full = history("b", 2, None);
    let marker = Checkpoint {
        sequence: 0,
        ..checkpoint("b", 1, &full)
    };
    assert!(check("b", &marker, None, &full).is_err());
}

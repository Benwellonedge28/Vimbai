# integrity/checkpoints: trusted markers of a history

Parent: [integrity](../mod.rs.md). This page covers every file in the folder.

## As built, 2027-01-01

All seven files are built and every acceptance case runs, in `tests.rs`. A `Checkpoint` is a Book, a position from 1 and the commitment
there; its own digest is made under the checkpoint purpose, with the format and algorithm, so it never equals a journal commitment.
`verify_checkpoint` refuses another Book's checkpoint and a signature checked over other bytes
(`LedgerError::SignatureNotOverThisCheckpoint`), then answers `HistoryTooShort`, `Conflict`, `MatchesUntrusted` or `MatchesTrusted`,
with the positions covered and the entries after it that are not. Trust needs all three: kept apart from the ledger, a signature bound
to these bytes, and a key valid when it signed; the key's state now is reported beside it. The module holds no key and checks no
signature. Taking checkpoints, signing them and keeping them apart is Security's and Ledger Services' part, still to come.

| Case | Test in `tests.rs` | Result |
| --- | --- | --- |
| CHK-01 | `chk_01_a_history_missing_its_last_entries_is_found_short` | Passes |
| CHK-02, CHK-03 | `chk_02_and_03_a_rebuilt_history_conflicts_and_a_checkpoint_the_rebuilder_made_is_never_trusted` | Passes |
| CHK-04 | `chk_04_a_checkpoint_of_another_book_is_refused` | Passes |
| CHK-05 | `chk_05_a_valid_signature_over_other_bytes_is_refused` | Passes |
| CHK-06 | `chk_06_entries_after_the_checkpoint_match_but_are_reported_as_not_covered` | Passes |
| CHK-07 | `chk_07_a_key_revoked_after_signing_reports_both_states` | Passes |

`history_binding.rs` and `sequence_binding.rs` take the commitments in order, as a verified walk gives them, rather than reading history
themselves; the model has no Merkle root yet, because Merkle trees are not built.

## The design

## Purpose and scope

A hash chain cannot show that its last entries were removed, or that the whole chain was replaced. A checkpoint can: it records
"this Book's history reached this commitment at this sequence", kept somewhere the ledger's own administrator cannot rewrite.

This module defines the record and checks it. Security signs and stores checkpoints, verifies signatures, and owns keys (OVL-089).
Ledger Services decides when to take one.

## Files

| File | Responsibility | Needs first |
| --- | --- | --- |
| `mod.rs` | Declarations only | none |
| `model.rs` | The checkpoint: scope, history id, sequence, head commitment, format version, and Merkle root when one is used | `hash_chains/chain_head.rs`, `foundation/scope.rs` |
| `history_binding.rs` | Check that the history contains the checkpoint's commitment | `model.rs`, `history/verification.rs` |
| `sequence_binding.rs` | Check that it sits at the stated sequence | `model.rs`, `history/ordering.rs` |
| `signed_evidence.rs` | Bind the result of a signature check done elsewhere to these exact checkpoint bytes. Holds no key | `model.rs`, `integrity/digest.rs` |
| `trusted_reference.rs` | State why a checkpoint is trusted: who issued it, by what means, and key status at signing and now | `model.rs`, `foundation/evidence.rs` |
| `verification.rs` | Combine the four checks | the files above |

## Results

| Result | Meaning |
| --- | --- |
| `MatchesTrusted` | The history contains a checkpoint with independent trust evidence, up to that sequence |
| `MatchesUntrusted` | It matches, but nothing shows the checkpoint came from an independent source. This proves nothing about replacement (LC-028) |
| `HistoryTooShort` | The history ends before the checkpoint. Entries are missing |
| `Conflict` | Same sequence, different commitment. The history or the checkpoint was replaced |
| `Unsupported`, `Incomplete`, `BudgetExhausted` | No conclusion |

Entries after the checkpoint are never covered by it, and the result states the covered range. If a signing key is later revoked,
report trust at signing and trust now separately. The checkpoint's bytes use the checkpoint purpose, so a journal commitment
cannot be passed off as one. A checkpoint stored only in the same database as the ledger is untrusted.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| CHK-01 | Last ten entries removed, trusted checkpoint at the old end | `HistoryTooShort` |
| CHK-02 | Whole chain rebuilt with one amount changed | `Conflict` |
| CHK-03 | Same as CHK-02 with a checkpoint rebuilt by the attacker | `MatchesUntrusted`, never trusted |
| CHK-04 | Checkpoint from another Book | refused for scope |
| CHK-05 | Valid signature over different checkpoint bytes | refused |
| CHK-06 | Entries added after the checkpoint | match, with those entries reported as not covered |
| CHK-07 | Key revoked after signing | both trust states reported |

# integrity/checkpoints: trusted markers of a history

Design only. Every test is **NotRun**. Parent: [integrity](../mod.rs.md).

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

# src/persistence_contracts/corruption_evidence.rs

## As built, 2027-01-01

When stored history does not verify, what is recorded is where and how: the Book, the place, what was expected and what was found. The history is never repaired by the check; repair is a separate, approved act.

| Rule | Where it is tested |
| --- | --- |
| A mismatch is recorded with both values | `a_mismatch_is_recorded_with_both_values` in this file |

## The design

<!-- Corruption Evidence owner evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `persistence_contracts/corruption_evidence` contract for history, recovery and receipt verifier. The pinned owner design declares `src/persistence_contracts/corruption_evidence.rs` at line 1290.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Record safe scoped discrepancy and verified owner references for investigation; never self-repair original history. A durable qualifier requires independent readback and actual backend evidence.

# Integration

~~~text
complete validated effect set and durable adapter observations
   ↓
Corruption Evidence owner evidence
   ↓
history, recovery and receipt verifier
~~~

# Scalability

No semantic limit is imposed on eligible scoped persistence contracts work. Keep owner persistence transactional and acquired resources bounded; no implicit promotion on interruption. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Keep owner persistence transactional and acquired resources bounded; no implicit promotion on interruption. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for Unavailable, MissingHistory, UnsupportedDurability. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with EffectSet, SourceCut, PersistedSequence, AdapterReceipt, Grade. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** Given: The writer stops between staging a journal header and atomic commit. Backend restart reveals receipts only for a different original operation. Expected: Do not report committed and do not leak a partial canonical header. Recheck the original operation; if evidence remains inconclusive keep Unknown. At this module, retain separate scoped records from before and after an unavailable required observation; preserve the previously qualified value and make local coverage visibly incomplete.

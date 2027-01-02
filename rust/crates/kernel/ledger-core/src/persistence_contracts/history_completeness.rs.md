# src/persistence_contracts/history_completeness.rs

## As built, 2027-01-01

Whether a store holds all of a Book's history up to a point: every place either holds an entry or is reserved on record. Any other empty place is missing, and the history is not complete.

| Rule | Where it is tested |
| --- | --- |
| A reserved place is not missing and an empty one is | `a_reserved_place_is_not_missing_and_an_empty_one_is` in this file |

## The design

<!-- History Completeness owner evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `persistence_contracts/history_completeness` contract for history, recovery and receipt verifier. The pinned owner design declares `src/persistence_contracts/history_completeness.rs` at line 1287.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Reconcile all expected ranges, missing records and reserved positions from authoritative observations. A durable qualifier requires independent readback and actual backend evidence.

# Integration

~~~text
complete validated effect set and durable adapter observations
   ↓
History Completeness owner evidence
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

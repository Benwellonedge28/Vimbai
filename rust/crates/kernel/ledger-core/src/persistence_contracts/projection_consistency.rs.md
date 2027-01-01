# src/persistence_contracts/projection_consistency.rs

## As built, 2027-01-01

A read model built from the ledger, such as a report table, may run ahead of or behind the ledger itself. An entry shown there but not held in the ledger is not posted, whatever the read model says.

| Rule | Where it is tested |
| --- | --- |
| An entry only the report shows is not posted | `an_entry_only_the_report_shows_is_not_posted` in this file |

## The design

<!-- Projection Consistency owner evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `persistence_contracts/projection_consistency` contract for history, recovery and receipt verifier. The pinned owner design declares `src/persistence_contracts/projection_consistency.rs` at line 1288.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Prevent mutable read model from serving as proof of a completed append not present in authoritative storage. A durable qualifier requires independent readback and actual backend evidence.

# Integration

~~~text
complete validated effect set and durable adapter observations
   ↓
Projection Consistency owner evidence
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

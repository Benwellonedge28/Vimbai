# src/distributed_contracts/conflicting_history.rs

## As built, 2027-01-01

When two copies of a history disagree, both are shown with where they part, and neither is chosen. Settling which is right is for a person with authority, and history is never rewritten to make them agree.

| Rule | Where it is tested |
| --- | --- |
| Both sides are kept and neither is chosen | `both_sides_are_kept_and_neither_is_chosen` in this file |

## The design

<!-- Conflicting History owner evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Core `distributed_contracts/conflicting_history` contract for distributed financial verifier. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/distributed_contracts/conflicting_history.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit. The pinned owner design declares `src/distributed_contracts/conflicting_history.rs` at line 1330.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose both competing editions and evidence, never auto-selecting a winner or modifying history. Only identical namespaces and compatible proof grades may be compared.

# Integration

~~~text
authorized owner and checkpoint evidence
   ↓
Conflicting History owner evidence
   ↓
distributed financial verifier
~~~

# Scalability

No semantic limit is imposed on eligible scoped distributed contracts work. Evaluate independent evidence partitions without treating missing sides as absent or resolved. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Evaluate independent evidence partitions without treating missing sides as absent or resolved. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for EpochMismatch, PartialCoverage, UnknownOutcome. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with Authority, Epoch, ScopedPartition, ContiguousCut, OwnerOutcome. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** Given: Two replicas report position 80 from different epochs, and one inter-Book participant cannot supply its commit receipt. Expected: Positions are incomparable and the grouped outcome is limited/unknown, not atomic success or global abort. At this module, retain separate scoped records from before and after an unavailable required observation; preserve the previously qualified value and make local coverage visibly incomplete.

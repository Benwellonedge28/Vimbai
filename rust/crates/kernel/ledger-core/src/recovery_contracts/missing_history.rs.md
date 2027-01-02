# src/recovery_contracts/missing_history.rs

## As built, 2027-01-01

Which parts of a history are missing. An interval that should hold entries and lacks some names them; an interval known to be empty is complete and says so. The two are never confused.

| Rule | Where it is tested |
| --- | --- |
| A missing entry and an empty interval are different answers | `a_missing_entry_and_an_empty_interval_are_different_answers` in this file |

## The design

# Ownership

This file owns the Ledger Core `recovery_contracts/missing_history` contract for responsible activation owner. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/recovery_contracts/missing_history.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 1489; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Know which intervals and expected IDs are absent, unavailable or withheld; no unobserved continuity.

Verification is separate from restore execution and approval to activate.

Reconciliation rule: Expected missing member IDs and unavailable coverage stay separate from explicit empty expected intervals.

# Integration

```text
actual isolated restore readback and approved recovery criteria
   ↓
rust/crates/kernel/ledger-core/src/recovery_contracts/missing_history.rs
   ↓
responsible activation owner
```

Logical typed contract: RecoveryId, SourceCut, TargetGeneration, EvidenceCoverage, OwnerDecision. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped recovery contracts work. Retain prior active pointer on incompatible or incomplete staged comparisons. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Retain prior active pointer on incompatible or incomplete staged comparisons. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for MissingHistory, Divergence, DecisionAbsent. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with RecoveryId, SourceCut, TargetGeneration, EvidenceCoverage, OwnerDecision. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

## lc99-07-local-src-recovery-contracts-missing-history-rs

New local acceptance (NotRun): A synthetic interval expects IDs 1,2,3 but 2 is missing, while another interval is explicitly empty; return missing 2 and complete empty separately.

Historical reference LC99-07 below is unresolved in the exact pinned master; it is retained as historical context, not recovered execution or case evidence.

LC99-07 acceptance (historical unresolved reference) (NotRun). In this module, compare two equal-sized restores, one with wrong history linkage, and ensure no silent activation. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

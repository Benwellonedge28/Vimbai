# src/recovery_contracts/replay_equivalence.rs

## As built, 2027-01-01

A replayed history is the same as the original only when it holds the same entries, by identity and edition. The same total over a different set of entries is reported as a mismatch, with the totals agreeing shown beside it.

| Rule | Where it is tested |
| --- | --- |
| The same twenty with one entry swapped is not equivalent | `the_same_twenty_with_one_entry_swapped_is_not_equivalent` in this file |

## The design

# Ownership

This file owns the Ledger Core `recovery_contracts/replay_equivalence` contract for responsible activation owner. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/recovery_contracts/replay_equivalence.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 1485; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Compare exact resulting record/effect IDs and versions; equal balance/count is insufficient.

Verification is separate from restore execution and approval to activate.

Reconciliation rule: A comparison of replayed observations must match constituent record identity and edition independently of displayed totals.

# Integration

```text
actual isolated restore readback and approved recovery criteria
   ↓
rust/crates/kernel/ledger-core/src/recovery_contracts/replay_equivalence.rs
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

## lc100-recovery-contracts-replay-equivalence

New local acceptance (NotRun): Two synthetic histories total 20 but one replaces member A with B; report identity mismatch and numeric agreement.

Historical reference LC99-07 below is unresolved in the exact pinned master or missing linked suite; it is retained as historical context, not recovered execution or case evidence.

LC99-07 acceptance (historical unresolved reference) (NotRun). In this module, compare two equal-sized restores, one with wrong history linkage, and ensure no silent activation. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

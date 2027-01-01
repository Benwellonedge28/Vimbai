# src/recovery_contracts/corrupted_history.rs

## As built, 2027-01-01

Walking a recovered history and listing every place that does not verify. The list is the answer; the history is not touched.

| Rule | Where it is tested |
| --- | --- |
| Every damaged place is listed and the history is left as found | `every_damaged_place_is_listed_and_the_history_is_left_as_found` in this file |

## The design

# Ownership

This file owns the Ledger Core `recovery_contracts/corrupted_history` contract for responsible activation owner. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/recovery_contracts/corrupted_history.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:1490](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L1490).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Return observed inconsistencies with scoped references and no mutation of committed records.

Verification is separate from restore execution and approval to activate.

**File-specific invariant:** Corruption observation records scoped original history reference and supplied inconsistency findings without repair or mutation of committed data.

# Integration

```text
actual isolated restore readback and approved recovery criteria
   ↓
rust/crates/kernel/ledger-core/src/recovery_contracts/corrupted_history.rs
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

[LC99-07 acceptance](../../LEDGER-DESIGN.md) (NotRun). In this module, compare two equal-sized restores, one with wrong history linkage, and ensure no silent activation. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

**File-specific proposed acceptance (NotRun):** Mock history review A cites mismatched record reference while B has supplied complete observation; reader preserves findings and neither rewrites history nor performs live recovery.

Original acceptance trace: `LC99-07`. This is design qualification only; execution and owner acceptance remain NotRun.

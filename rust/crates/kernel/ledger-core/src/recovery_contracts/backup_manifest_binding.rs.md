# src/recovery_contracts/backup_manifest_binding.rs

## As built, 2027-01-01

A backup's manifest says what it should hold. What counts is what an inspection of the archive found, restored somewhere apart; a manifest alone proves nothing about the archive.

| Rule | Where it is tested |
| --- | --- |
| A manifest without an inspection verifies nothing | `a_manifest_without_an_inspection_verifies_nothing` in this file |

## The design

# Ownership

This file owns the Ledger Core `recovery_contracts/backup_manifest_binding` contract for responsible activation owner. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/recovery_contracts/backup_manifest_binding.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:1487](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L1487).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Bind expected scope, version, members and owner reference to actual inspected archive evidence and isolated restore.

Verification is separate from restore execution and approval to activate.

**File-specific invariant:** Manifest reference preserves exact expected member IDs, supplied inspected archive reference and isolated restore observation separately from a metadata claim.

# Integration

```text
actual isolated restore readback and approved recovery criteria
   ↓
rust/crates/kernel/ledger-core/src/recovery_contracts/backup_manifest_binding.rs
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

**File-specific proposed acceptance (NotRun):** Two synthetic manifests share count and label but different member identity pointers, one lacking supplied restore observation; reader reports missing coverage.

Original acceptance trace: `LC99-07`. This is design qualification only; execution and owner acceptance remain NotRun.

# src/recovery_contracts/mod.rs

## As built, 2027-01-01

What a recovery must show before the ledger is trusted again. Database and Ledger Services run recoveries.

## The design

# Ownership

This file owns the Ledger Core `recovery_contracts/mod` contract for responsible activation owner. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/recovery_contracts/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:1479](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L1479).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose pure staged recovery qualification without restoring files, dispatching replay or switching active state.

Verification is separate from restore execution and approval to activate.

**File-specific invariant:** Recovery facade exposes staged qualification descriptors and supplied restart/readback observation metadata, never restores or activates anything. Exact owning direct interfaces: failure_classification.rs, recovery_boundary.rs, last_verified_state.rs, history_reconstruction.rs, replay_requirements.rs, replay_equivalence.rs, snapshot_verification.rs, backup_manifest_binding.rs, checkpoint_verification.rs, missing_history.rs, corrupted_history.rs, divergent_history.rs, restoration_requirements.rs, migration_verification.rs, activation_verification.rs. Direct owner-local child contracts: `activation_verification.rs.md`, `backup_manifest_binding.rs.md`, `checkpoint_verification.rs.md`, `corrupted_history.rs.md`, `divergent_history.rs.md`, `failure_classification.rs.md`, `history_reconstruction.rs.md`, `last_verified_state.rs.md`, `migration_verification.rs.md`, `missing_history.rs.md`, `recovery_boundary.rs.md`, `replay_equivalence.rs.md`, `replay_requirements.rs.md`, `restoration_requirements.rs.md`, `snapshot_verification.rs.md`.

# Integration

```text
actual isolated restore readback and approved recovery criteria
   ↓
rust/crates/kernel/ledger-core/src/recovery_contracts/mod.rs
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

**File-specific proposed acceptance (NotRun):** Two mock staged restore results have equal count but differ expected-member coverage; reader marks incomplete and retains original serving-state metadata.

Original acceptance trace: `LC99-07`. This is design qualification only; execution and owner acceptance remain NotRun.

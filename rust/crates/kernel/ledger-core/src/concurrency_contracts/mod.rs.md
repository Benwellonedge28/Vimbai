# concurrency_contracts/mod.rs

## As built, 2027-01-01

What a writer must show about the state it read. The store enforces it; the kernel states the rule.

## The design

# Ownership

This file owns the Ledger Core `concurrency_contracts/mod` contract for atomic posting or reversal executor. Its source destination, `rust/crates/kernel/ledger-core/src/concurrency_contracts/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:1212](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L1212).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Define pure state-transition and concurrency requirements; Runtime/adapters perform native execution and isolation.

Pure validation describes the required concurrent behavior; adapters actually enforce it.

**File-specific invariant:** Concurrency facade exposes pure requirement and supplied outcome descriptors independently from adapter actual execution; it never schedules or locks records. Exact owning direct interfaces: state_version.rs, expected_state.rs, preconditions.rs, read_dependencies.rs, write_effects.rs, conflict.rs, conflict_classification.rs, compare_and_swap.rs, fencing.rs, isolation_requirements.rs, serialisation_requirements.rs, snapshot_binding.rs, atomic_group.rs, stale_validation.rs, retry_equivalence.rs, concurrent_reversal.rs, concurrent_period_closure.rs, verification.rs. Direct owner-local child contracts: `atomic_group.rs.md`, `compare_and_swap.rs.md`, `concurrent_period_closure.rs.md`, `concurrent_reversal.rs.md`, `conflict.rs.md`, `conflict_classification.rs.md`, `expected_state.rs.md`, `fencing.rs.md`, `isolation_requirements.rs.md`, `preconditions.rs.md`, `read_dependencies.rs.md`, `retry_equivalence.rs.md`, `serialisation_requirements.rs.md`, `snapshot_binding.rs.md`, `stale_validation.rs.md`, `state_version.rs.md`, `verification.rs.md`, `write_effects.rs.md`.

# Integration

```text
expected owner state and adapter transaction evidence
   ↓
rust/crates/kernel/ledger-core/src/concurrency_contracts/mod.rs
   ↓
atomic posting or reversal executor
```

Logical typed contract: ExpectedState, AuthorityFence, ReadDependencies, AppliedEffect. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped concurrency contracts work. Use bounded immutable preparation and native owner execution without concurrent silent overwrite. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Use bounded immutable preparation and native owner execution without concurrent silent overwrite. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for StaleState, FenceMismatch, Conflict. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with ExpectedState, AuthorityFence, ReadDependencies, AppliedEffect. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

[LC98-09 acceptance](../../LEDGER-DESIGN.md) (NotRun). In this module, race two consumers of a one-time effect and re-read actual durable results. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

**File-specific proposed acceptance (NotRun):** Two synthetic competing proposal descriptors cite same original effect with different expected revisions; recorded outcome metadata remains distinct and import does not execute work.

Original acceptance trace: `LC98-09`. This is design qualification only; execution and owner acceptance remain NotRun.

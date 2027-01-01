# src/distributed_contracts/mod.rs

## As built, 2027-01-01

References for ledgers that run in more than one place. Agreement between places is not built.

## The design

# Ownership

This file owns the Ledger Core `distributed_contracts/mod` contract for distributed financial verifier. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/distributed_contracts/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:1320](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L1320).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Publish financial constraints and readback evidence without owning consensus or transport.

Only identical namespaces and compatible proof grades may be compared.

**File-specific invariant:** Combine opaque participant, segment, ledger and supplied outcome coverage references, not transport, consensus or commitment execution. Direct owner-local child contracts: `authority_reference.rs.md`, `causal_evidence.rs.md`, `checkpoint_agreement.rs.md`, `conflicting_history.rs.md`, `cross_ledger/mod.rs.md`, `fencing_requirements.rs.md`, `finality_evidence.rs.md`, `ledger_identity.rs.md`, `ordering_requirements.rs.md`, `partition_reference.rs.md`, `replica_reference.rs.md`, `replication/mod.rs.md`, `sequence_binding.rs.md`.

# Integration

```text
authorized owner and checkpoint evidence
   ↓
rust/crates/kernel/ledger-core/src/distributed_contracts/mod.rs
   ↓
distributed financial verifier
```

Logical typed contract: Authority, Epoch, ScopedPartition, ContiguousCut, OwnerOutcome. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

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

[LC99-03 acceptance](../../LEDGER-DESIGN.md) (NotRun). In this module, compare equal offsets across distinct epochs and drop required participant evidence. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

**File-specific proposed acceptance (NotRun):** Toy equal segment offsets from different ledgers remain distinct; expected second participant missing result prevents complete workflow status.

Original acceptance trace: `LC99-03`. This is design qualification only; execution and owner acceptance remain NotRun.

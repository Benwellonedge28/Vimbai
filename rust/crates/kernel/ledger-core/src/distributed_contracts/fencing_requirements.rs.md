# src/distributed_contracts/fencing_requirements.rs

## As built, 2027-01-01

A writer in a split system commits only while it holds the current fence for that Book, checked at commit. A fence recorded when the work was prepared is a label, not the right to write now.

| Rule | Where it is tested |
| --- | --- |
| A fence from preparation does not survive a new writer | `a_fence_from_preparation_does_not_survive_a_new_writer` in this file |

## The design

# Ownership

This file owns the Ledger Core `distributed_contracts/fencing_requirements` contract for distributed financial verifier. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/distributed_contracts/fencing_requirements.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:1328](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L1328).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Require verified current owner writer fence at commit for scoped effects, not a cached preparation grant.

Only identical namespaces and compatible proof grades may be compared.

**File-specific invariant:** Fencing requirement descriptor retains exact original operation and supplied writer-fence evidence reference as metadata; a recorded preparation label does not establish current authority or a committed outcome.

# Integration

```text
authorized owner and checkpoint evidence
   ↓
rust/crates/kernel/ledger-core/src/distributed_contracts/fencing_requirements.rs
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

**File-specific proposed acceptance (NotRun):** Two fictional write proposals share amount but differ supplied epoch/fence observation pointers, only earlier has a historical review. Reader reports distinct evidence coverage and no writer or financial action.

Original acceptance trace: `LC99-03`. This is design qualification only; execution and owner acceptance remain NotRun.

# src/distributed_contracts/authority_reference.rs

## As built, 2027-01-01

Whose word a piece of distributed evidence carries: the owner's namespace and the epoch it was seen in. Evidence from two namespaces, or two epochs, is never compared as though it were one authority's.

| Rule | Where it is tested |
| --- | --- |
| Evidence from another namespace or epoch is not compared | `evidence_from_another_namespace_or_epoch_is_not_compared` in this file |

## The design

# Ownership

This file owns the Ledger Core `distributed_contracts/authority_reference` contract for distributed financial verifier. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/distributed_contracts/authority_reference.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact owning design pin: [rust/crates/kernel/ledger-core/LEDGER-DESIGN.md:1321](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md#L1321).

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Bind independent owner namespace and epoch before interpreting any distributed evidence.

Only identical namespaces and compatible proof grades may be compared.

**File-specific invariant:** Distributed authority reference descriptor binds opaque owner namespace and supplied observation epoch independently of any actual authority grant, consensus or writer election.

# Integration

```text
authorized owner and checkpoint evidence
   ↓
rust/crates/kernel/ledger-core/src/distributed_contracts/authority_reference.rs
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

**File-specific proposed acceptance (NotRun):** Two mock owner references share label but different namespace and epoch IDs; comparison preserves originating namespaces and reports incompatible evidence instead of merging. No network or activation.

Original acceptance trace: `LC99-03`. This is design qualification only; execution and owner acceptance remain NotRun.

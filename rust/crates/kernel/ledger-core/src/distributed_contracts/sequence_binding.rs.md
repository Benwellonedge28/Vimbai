# src/distributed_contracts/sequence_binding.rs

## As built, 2027-01-01

A sequence number means something only with its namespace, partition and epoch. Two fours from different namespaces are not equal.

| Rule | Where it is tested |
| --- | --- |
| Sequence four in two namespaces is two places | `sequence_four_in_two_namespaces_is_two_places` in this file |

## The design

# Ownership

This file owns the Ledger Core `distributed_contracts/sequence_binding` contract for distributed financial verifier. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/distributed_contracts/sequence_binding.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 1325; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Require source namespace, partition and epoch; matching sequence integers alone are incomparable.

Only identical namespaces and compatible proof grades may be compared.

Reconciliation rule: Equal numeric positions are distinct when their stream namespace differs.

# Integration

```text
authorized owner and checkpoint evidence
   ↓
rust/crates/kernel/ledger-core/src/distributed_contracts/sequence_binding.rs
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

## lc100-distributed-contracts-sequence-binding

New local acceptance (NotRun): Two observations use sequence 4 in namespaces N1 and N2; preserve both identity tuples and their non-equivalent comparison result.

Historical reference LC99-03 below is unresolved in the exact pinned master or missing linked suite; it is retained as historical context, not recovered execution or case evidence.

LC99-03 acceptance (historical unresolved reference) (NotRun). In this module, compare equal offsets across distinct epochs and drop required participant evidence. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

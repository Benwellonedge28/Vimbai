# src/distributed_contracts/ordering_requirements.rs

## As built, 2027-01-01

Order exists inside one stream. Records from different streams are grouped by stream, each in its own order; no single order across them is claimed.

| Rule | Where it is tested |
| --- | --- |
| Two streams are kept apart each in order | `two_streams_are_kept_apart_each_in_order` in this file |

## The design

# Ownership

This file owns the Ledger Core `distributed_contracts/ordering_requirements` contract for distributed financial verifier. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/distributed_contracts/ordering_requirements.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 1327; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Require unique durable order per scope and independent cross-scope interpretation; no global numeric cursor assumption.

Only identical namespaces and compatible proof grades may be compared.

Reconciliation rule: Sequence ordering remains defined only within its declared record lineage.

# Integration

```text
authorized owner and checkpoint evidence
   ↓
rust/crates/kernel/ledger-core/src/distributed_contracts/ordering_requirements.rs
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

## lc100-distributed-contracts-ordering-requirements

New local acceptance (NotRun): Two synthetic streams have positions 1 and 2 respectively; returned observations carry separate stream IDs and no combined global ordering claim.

Historical reference LC99-03 below is unresolved in the exact pinned master or missing linked suite; it is retained as historical context, not recovered execution or case evidence.

LC99-03 acceptance (historical unresolved reference) (NotRun). In this module, compare equal offsets across distinct epochs and drop required participant evidence. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

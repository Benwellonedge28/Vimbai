# src/transaction/ordering.rs

## As built, 2027-01-01

Positions compare only within one stream. Position four in one Book and position four in another are two different places and neither comes first.

| Rule | Where it is tested |
| --- | --- |
| The same number in two streams does not compare | `the_same_number_in_two_streams_does_not_compare` in this file |

## The design

# Ownership

This file owns the Ledger Core `transaction/ordering` contract for durable outcome resolver. Its source destination, `rust/crates/kernel/ledger-core/src/transaction/ordering.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 701; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Use explicit ledger stream, namespace and position; do not order unrelated streams by the same scalar.

Same original input can retry; a different effect set under the same operation cannot.

Reconciliation rule: Position comparison includes lineage identity; unrelated streams sharing position are incomparable.

# Integration

```text
immutable original intent and effect/attempt records
   ↓
rust/crates/kernel/ledger-core/src/transaction/ordering.rs
   ↓
durable outcome resolver
```

Logical typed contract: OperationId, AttemptId, RequestEdition, EffectSet, Outcome. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped transaction work. Separate attempt metadata from the durable mapping and preserve unconfirmed outcomes. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Separate attempt metadata from the durable mapping and preserve unconfirmed outcomes. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for IdentityConflict, IncompleteReceipt, UnknownCommit. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with OperationId, AttemptId, RequestEdition, EffectSet, Outcome. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

## lc98-04-local-src-transaction-ordering-rs

New local acceptance (NotRun): Fixture A stream S1 position 4 and B stream S2 position 4 retain distinct scoped positions.

Historical reference LC98-04 below is unresolved in the exact pinned master; it is retained as historical context, not recovered execution or case evidence.

LC98-04 acceptance (historical unresolved reference) (NotRun). In this module, retry same input, then changed input, and verify exactly one committed effect set. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

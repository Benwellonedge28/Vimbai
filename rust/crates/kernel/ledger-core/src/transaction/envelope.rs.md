# src/transaction/envelope.rs

## As built, 2027-01-01

A request as it arrives: the operation, its Book, its source, the edition it expects and the entry. Anything left out stays left out; the envelope never fills in a default.

| Rule | Where it is tested |
| --- | --- |
| A missing expected edition stays missing | `a_missing_expected_edition_stays_missing` in this file |

## The design

# Ownership

This file owns the Ledger Core `transaction/envelope` contract for durable outcome resolver. Its source destination, `rust/crates/kernel/ledger-core/src/transaction/envelope.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 696; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Carry accepted operation, typed scope, preconditions and exact record payload together without silent defaults.

Same original input can retry; a different effect set under the same operation cannot.

Reconciliation rule: An observed request envelope preserves explicit scope, source identity and omitted fields without filling defaults.

# Integration

```text
immutable original intent and effect/attempt records
   ↓
rust/crates/kernel/ledger-core/src/transaction/envelope.rs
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

## lc100-transaction-envelope

New local acceptance (NotRun): A fixture envelope has source X and absent expected revision; round trip retains X and missing revision explicitly.

Historical reference LC98-04 below is unresolved in the exact pinned master or missing linked suite; it is retained as historical context, not recovered execution or case evidence.

LC98-04 acceptance (historical unresolved reference) (NotRun). In this module, retry same input, then changed input, and verify exactly one committed effect set. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

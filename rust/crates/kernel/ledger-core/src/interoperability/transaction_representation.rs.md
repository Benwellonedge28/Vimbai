# src/interoperability/transaction_representation.rs

## As built, 2027-01-01

A transaction written out for another system keeps three things apart: what was asked, the entry it made, and the store's receipt. A missing receipt is written as missing.

| Rule | Where it is tested |
| --- | --- |
| An effect without a receipt keeps its receipt empty | `an_effect_without_a_receipt_keeps_its_receipt_empty` in this file |

## The design

# Ownership

This file owns the Ledger Core `interoperability/transaction_representation` contract for staged migration verifier. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/interoperability/transaction_representation.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 1523; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Keep request, effect and durable receipt independent and retain original durable identity across formats.

Valid container format never establishes exact semantic equivalence or permission.

Reconciliation rule: Read-side transaction request, observed effect reference and durable receipt evidence remain separate representation fields.

# Integration

```text
authorized versioned portable records and immutable owner mappings
   ↓
rust/crates/kernel/ledger-core/src/interoperability/transaction_representation.rs
   ↓
staged migration verifier
```

Logical typed contract: FormatVersion, ScopedIdentity, ExactFields, RelationshipMap, DeclaredCoverage. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped interoperability work. Parse incrementally under explicit budgets and never write active data while inspecting. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Parse incrementally under explicit budgets and never write active data while inspecting. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for UnsupportedFormat, IdentityCollision, LossyConversion. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with FormatVersion, ScopedIdentity, ExactFields, RelationshipMap, DeclaredCoverage. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

## lc99-08-local-src-interoperability-transaction-representation-rs

New local acceptance (NotRun): A candidate request exists with effect ID but no receipt; round-trip and preserve absent receipt and original effect reference separately.

Historical reference LC99-08 below is unresolved in the exact pinned master; it is retained as historical context, not recovered execution or case evidence.

LC99-08 acceptance (historical unresolved reference) (NotRun). In this module, decode exact values while replacing a required destination link, and preserve separate verification results. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

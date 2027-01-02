# src/interoperability/import_validation.rs

## As built, 2027-01-01

Inspecting an import before anything is published: fields the ledger does not know, mappings that do not resolve, and evidence that is missing are each reported. Nothing is published by the inspection.

| Rule | Where it is tested |
| --- | --- |
| An unknown field or an unmapped account keeps the import back | `an_unknown_field_or_an_unmapped_account_keeps_the_import_back` in this file |

## The design

# Ownership

This file owns the Ledger Core `interoperability/import_validation` contract for staged migration verifier. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/interoperability/import_validation.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 1529; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Inspect in isolation and report unsupported fields, bad mappings and incomplete proof prior to any publish decision.

Valid container format never establishes exact semantic equivalence or permission.

Reconciliation rule: Read-only inspection retains observed decode outcome and unresolved source mapping separately from actual publication status.

# Integration

```text
authorized versioned portable records and immutable owner mappings
   ↓
rust/crates/kernel/ledger-core/src/interoperability/import_validation.rs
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

Historical named case `LC99-08` (NotRun), exact verified owner master line 2507; [owner master](../../LEDGER-DESIGN.md).

File-specific proposed acceptance (NotRun): An inspected package has one unknown required reference; return readable and mapping incomplete, with no issued-record claim.

[LC99-08 acceptance](../../LEDGER-DESIGN.md) (NotRun). In this module, decode exact values while replacing a required destination link, and preserve separate verification results. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

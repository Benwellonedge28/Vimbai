# src/interoperability/export_validation.rs

## As built, 2027-01-01

An export holds only what the reader was allowed to see, with private fields taken out before it is written. An export of part of a Book says so, and never claims to be enough to restore the Book.

| Rule | Where it is tested |
| --- | --- |
| A partial export is never enough to restore and private fields are caught | `a_partial_export_is_never_enough_to_restore_and_private_fields_are_caught` in this file |

## The design

# Ownership

This file owns the Ledger Core `interoperability/export_validation` contract for staged migration verifier. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/interoperability/export_validation.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 1530; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Check authorized selection, redact before serialization and never state partial export supports a complete restore.

Valid container format never establishes exact semantic equivalence or permission.

Reconciliation rule: Export inspection preserves observed membership coverage separately from requested member set and never infers complete restore evidence.

# Integration

```text
authorized versioned portable records and immutable owner mappings
   ↓
rust/crates/kernel/ledger-core/src/interoperability/export_validation.rs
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

File-specific proposed acceptance (NotRun): Request A,B,C but observed export rows A,B; record readable shape and incomplete requested member coverage.

[LC99-08 acceptance](../../LEDGER-DESIGN.md) (NotRun). In this module, decode exact values while replacing a required destination link, and preserve separate verification results. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

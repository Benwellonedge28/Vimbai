# src/interoperability/journal_representation.rs

## As built, 2027-01-01

A journal line written out for another system: its ids, Book, side, exact amount and currency, and the entry's days. Two lines of ten dollars, one debit and one credit, stay two lines; nothing is netted.

| Rule | Where it is tested |
| --- | --- |
| A debit and a credit of the same amount stay two lines | `a_debit_and_a_credit_of_the_same_amount_stay_two_lines` in this file |

## The design

# Ownership

This file owns the Ledger Core `interoperability/journal_representation` contract for staged migration verifier. Its implementation or test destination, `rust/crates/kernel/ledger-core/src/interoperability/journal_representation.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 1522; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Preserve journal and line IDs, typed scope, exact currency and direction, and recorded/effective times.

Valid container format never establishes exact semantic equivalence or permission.

Reconciliation rule: Journal-line representation retains exact original side, amount, currency and source identity across format boundaries.

# Integration

```text
authorized versioned portable records and immutable owner mappings
   ↓
rust/crates/kernel/ledger-core/src/interoperability/journal_representation.rs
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

## lc99-08-local-src-interoperability-journal-representation-rs

New local acceptance (NotRun): Two synthetic line refs share amount USD 10 but one debit, another credit; round trip both sides and IDs without netting.

Historical reference LC99-08 below is unresolved in the exact pinned master; it is retained as historical context, not recovered execution or case evidence.

LC99-08 acceptance (historical unresolved reference) (NotRun). In this module, decode exact values while replacing a required destination link, and preserve separate verification results. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

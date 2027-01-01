## As built, 2027-01-01

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`BookId`, `OrganisationId`, `AccountId`, `EntryId`, `LineId` and `OperationId`, each its own type with its own kind byte, so the same text as an account and as a Book encodes differently.

# Ownership

This file owns the Ledger Core `foundation/identifiers` contract for ledger validation entry point. Its source destination, `rust/crates/kernel/ledger-core/src/foundation/identifiers.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 347; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Use different types for journal, line, operation, attempt, effect and receipt IDs to prevent substitution.

Scope namespaces and qualified evidence are never inferred from an identifier's printable form.

Reconciliation rule: Each identifier carries its declared kind in addition to printable label.

# Integration

```text
owner-issued scope, typed IDs and evidence editions
   ↓
rust/crates/kernel/ledger-core/src/foundation/identifiers.rs
   ↓
ledger validation entry point
```

Logical typed contract: Scope, OperationId, EffectId, Version, EvidenceRef. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped foundation work. Reject over-budget selections explicitly without losing required state. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Reject over-budget selections explicitly without losing required state. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for InvalidReference, UnsupportedVersion, EvidenceMissing. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with Scope, OperationId, EffectId, Version, EvidenceRef. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

## lc98-01-local-src-foundation-identifiers-rs

New local acceptance (NotRun): Journal J and line J share text but differ type tags; parsing each returns its own kind and comparison does not equate them.

Historical reference LC98-01 below is unresolved in the exact pinned master; it is retained as historical context, not recovered execution or case evidence.

LC98-01 acceptance (historical unresolved reference) (NotRun). In this module, change the namespace while holding the printable value equal. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

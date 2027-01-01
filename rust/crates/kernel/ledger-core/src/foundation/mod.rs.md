## As built, 2027-01-01

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares `errors`, `identifiers` and `scope`. The other foundation files are not built yet.

# Ownership

This file owns the Ledger Core `foundation/mod` contract for ledger validation entry point. Its source destination, `rust/crates/kernel/ledger-core/src/foundation/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 345; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Expose stable kernel vocabulary without exposing internal validation scaffolding or adapter APIs.

Scope namespaces and qualified evidence are never inferred from an identifier's printable form.

Reconciliation rule: Core foundation facade exposes independent identity, version, exact value and evidence status attributes through typed read contracts. Direct child contracts: `capabilities.rs`, `contracts.rs`, `errors.rs`, `evidence.rs`, `identifiers.rs`, `limits.rs`, `results.rs`, `scope.rs`, `types.rs`, `versions.rs`.

# Integration

```text
owner-issued scope, typed IDs and evidence editions
   ↓
rust/crates/kernel/ledger-core/src/foundation/mod.rs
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

Historical named case `LC98-01` (NotRun), exact verified owner master line 2521; [owner master](../../LEDGER-DESIGN.md).

File-specific proposed acceptance (NotRun): Two source records share display ID X but differ kind and version; round-trip with both original qualified identity tuples and observed grades.

[LC98-01 acceptance](../../LEDGER-DESIGN.md) (NotRun). In this module, change the namespace while holding the printable value equal. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

# foundation/results.rs

## As built, 2027-01-01

A result as the kernel gives it: whether the input was accepted, kept apart from whether it was durably written. The kernel can only assess; a store's receipt says whether anything was written, and until one is given that is unknown, not assumed.

| Rule | Where it is tested |
| --- | --- |
| An accepted entry without a receipt is accepted and not known to be written | `an_accepted_entry_without_a_receipt_is_accepted_and_not_known_to_be_written` in this file |

## The design

# Ownership

This file owns the Ledger Core `foundation/results` contract for ledger validation entry point. Its source destination, `rust/crates/kernel/ledger-core/src/foundation/results.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 352; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Transport exact accepted intent and violations separately from later adapter-qualified durable outcome.

Scope namespaces and qualified evidence are never inferred from an identifier's printable form.

Reconciliation rule: A result envelope distinguishes assessed input from separately observed durable outcome.

# Integration

```text
owner-issued scope, typed IDs and evidence editions
   ↓
rust/crates/kernel/ledger-core/src/foundation/results.rs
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

## lc98-01-local-src-foundation-results-rs

New local acceptance (NotRun): A synthetic result contains an accepted assessment without receipt evidence; return assessment status and durable status unavailable separately.

Historical reference LC98-01 below is unresolved in the exact pinned master; it is retained as historical context, not recovered execution or case evidence.

LC98-01 acceptance (historical unresolved reference) (NotRun). In this module, change the namespace while holding the printable value equal. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

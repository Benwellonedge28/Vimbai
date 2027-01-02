# src/journal/mod.rs

## As built, 2027-01-01

The journal as a whole: its entries by identity.

## The design

# Ownership

This file owns the Ledger Core `journal/mod` contract for posting intent or readback verifier. Its source destination, `rust/crates/kernel/ledger-core/src/journal/mod.rs`, is planned in the [pinned crate design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md) and is not implemented at this commit.

Exact planned placement: [pinned master](../../LEDGER-DESIGN.md) at source line 573; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Publish immutable journal rules without operating a draft store or implementing posting execution.

Exact immutable lines and complete membership remain associated across original and correction editions.

Reconciliation rule: Journal record facade preserves immutable source references and exact per-line observed values independently from aggregate grade. Direct child contracts: `batch.rs`, `classification.rs`, `compound.rs`, `draft_constraints.rs`, `entry.rs`, `header.rs`, `identity.rs`, `immutable_payload.rs`, `lifecycle_contract.rs`, `line.rs`, `linkage.rs`, `metadata.rs`, `posted_constraints.rs`, `sequence.rs`, `source.rs`, `verification.rs`.

# Integration

```text
scope-bound journal and owner-visible source editions
   ↓
rust/crates/kernel/ledger-core/src/journal/mod.rs
   ↓
posting intent or readback verifier
```

Logical typed contract: JournalId, LineId, Scope, EffectKind, RecordedCut. Reuse canonical owner types or adapters; these are contract roles, not declared Rust APIs at this pin.

# Scalability

No semantic limit is imposed on eligible scoped journal work. Check canonical membership in stable order with bounded state and refuse incomplete authoritative output. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Check canonical membership in stable order with bounded state and refuse incomplete authoritative output. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for MissingLine, WrongScope, InvalidLink. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with JournalId, LineId, Scope, EffectKind, RecordedCut. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

Historical named case `LC98-03` (NotRun), exact verified owner master line 2525; [owner master](../../LEDGER-DESIGN.md).

File-specific proposed acceptance (NotRun): A synthetic journal header names two lines but observation shows one; return header identity, observed line and partial coverage separately.

[LC98-03 acceptance](../../LEDGER-DESIGN.md) (NotRun). In this module, remove one required line or change reversal multiplicity while holding group totals constant. Check the stated invariant, typed result or refusal, comparable cut and absence of unintended writes.

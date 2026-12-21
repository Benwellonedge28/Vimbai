# Ownership

This file owns deletion guard within the Database adapter’s immutability boundary. Its planned source is named in the [owning master](../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact repository placement verified against [pinned master](../../DATABASE-DESIGN.md) line 1605 for `rust/crates/adapters/database/src/immutability/deletion_guard.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Common types, accounting calculations, ledger validation, organization authority or Runtime lifecycle.

# Invariants

Distinguish authorized deletion of an eligible object from forbidden destruction of retained commitment.

Reconciliation rule: Deletion-disposition metadata distinguishes a requested change from externally qualified eligibility and retained immutable commitment; absent disposition is not deletion proof.

# Integration

```text
Owner-qualified commitment and revision request
   ↓
Database immutability/deletion_guard
   ↓
Durable guarded record write
```

# Scalability

No semantic limit is imposed on qualified immutability records. Use scoped configurable compute, byte and storage budgets. Return explicit incomplete coverage rather than truncating required evidence.

# Determinism

Use pinned versions, deterministic typed semantics and stable ordering. Arrival order, current wall clock, and backend defaults do not change meaning.

# Resource safety

Use Safe Rust with scoped workers, fallible reservations, and one owner per cursor/handle. Release scarce resources exactly once and avoid sensitive diagnostic payloads.

# Errors

Separate unsupported capability, invalid input, refused scope, unverified coverage and budget exhaustion. Preserve the last qualified result on error.

# Serialization

Use versioned fields for original record, revision lineage, operation scope, retention policy and owner decision. Keep absent, null, zero, and unsupported distinct where semantically relevant.

# Testing

File-specific proposed acceptance (NotRun): An inert deletion request marker targets a retained commitment reference without eligible disposition. Report refused/unqualified and retain original record metadata; do no deletion.

Case trace: [DATABASE-DESIGN.md](../../DATABASE-DESIGN.md) / DB93-04.

DB93-04 (NotRun), in the [owning master](../../DATABASE-DESIGN.md). Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.

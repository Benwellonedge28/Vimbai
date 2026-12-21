# Ownership

This file owns replicated write binding within the Database adapter’s replication_binding boundary. Its planned source is named in the [owning master](../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact repository placement verified against [pinned master](../../DATABASE-DESIGN.md) line 2450 for `rust/crates/adapters/database/src/replication_binding/replicated_write_binding.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Common types, accounting calculations, ledger validation, organization authority or Runtime lifecycle.

# Invariants

Use owner-approved apply contract under current authority; a replica cannot mint canonical posting on copy.

Reconciliation rule: Replicated effect-summary metadata keeps originating authoritative identity and local observation separately; a copy reference cannot mint another original commitment.

# Integration

```text
Authorized committed change feed
   ↓
Database replication_binding/replicated_write_binding
   ↓
Fenced receiver and scoped cursor
```

# Scalability

No semantic limit is imposed on qualified replication_binding records. Use scoped configurable compute, byte and storage budgets. Return explicit incomplete coverage rather than truncating required evidence.

# Determinism

Use pinned versions, deterministic typed semantics and stable ordering. Arrival order, current wall clock, and backend defaults do not change meaning.

# Resource safety

Use Safe Rust with scoped workers, fallible reservations, and one owner per cursor/handle. Release scarce resources exactly once and avoid sensitive diagnostic payloads.

# Errors

Separate unsupported capability, invalid input, refused scope, unverified coverage and budget exhaustion. Preserve the last qualified result on error.

# Serialization

Use versioned fields for source, scope, immutable change, epoch, position and evidence grade. Keep absent, null, zero, and unsupported distinct where semantically relevant.

# Testing

File-specific proposed acceptance (NotRun): Two inert replica summaries refer to the same owner effect ID, one with a local staged marker. Count one original identity and retain separate replica states; no write/application.

Case trace: [DATABASE-DESIGN.md](../../DATABASE-DESIGN.md) / DB93-05.

DB93-05 (NotRun), in the [owning master](../../DATABASE-DESIGN.md). Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.

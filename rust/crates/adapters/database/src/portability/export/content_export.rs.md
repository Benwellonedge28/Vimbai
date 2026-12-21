# Ownership

This file owns content export within the Database adapter’s portability boundary. Its planned source is named in the [owning master](../../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact planned placement: [pinned master](../../../DATABASE-DESIGN.md) at source line 2810; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common types, accounting calculations, ledger validation, organization authority or Runtime lifecycle.

# Invariants

Verify actual bytes for required permitted objects without silently synthesizing missing blobs.

Reconciliation rule: Export descriptor records the supplied source cut and typed content inventory separately from accepted delivery or business effect.

# Integration

```text
Authorized stable snapshot and migration contract
   ↓
Database portability/content_export
   ↓
Verifying staged target
```

# Scalability

No semantic limit is imposed on qualified portability records. Use scoped configurable compute, byte and storage budgets. Return explicit incomplete coverage rather than truncating required evidence.

# Determinism

Use pinned versions, deterministic typed semantics and stable ordering. Arrival order, current wall clock, and backend defaults do not change meaning.

# Resource safety

Use Safe Rust with scoped workers, fallible reservations, and one owner per cursor/handle. Release scarce resources exactly once and avoid sensitive diagnostic payloads.

# Errors

Separate unsupported capability, invalid input, refused scope, unverified coverage and budget exhaustion. Preserve the last qualified result on error.

# Serialization

Use versioned fields for export/import identity, manifest, source cut, endpoint mapping and activation receipt. Keep absent, null, zero, and unsupported distinct where semantically relevant.

# Testing

Historical named case `DB93-07` (NotRun), exact verified owner master line 4682; [owner master](../../../DATABASE-DESIGN.md).

File-specific proposed acceptance (NotRun): Fake export file lists A/B with source C2, no recipient receipt; show inventory and delivery unknown.

DB93-07 (NotRun), in the [owning master](../../../DATABASE-DESIGN.md). Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.

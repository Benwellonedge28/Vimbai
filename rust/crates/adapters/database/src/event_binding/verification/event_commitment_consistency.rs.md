# Ownership

This file owns event commitment consistency within the Database adapter’s event_binding boundary. Its planned source is named in the [owning master](../../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact planned placement: [pinned master](../../../DATABASE-DESIGN.md) at source line 2596; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common types, accounting calculations, ledger validation, organization authority or Runtime lifecycle.

# Invariants

Compare source operation, event digest and committed reference; aggregate counts do not prove coverage.

Reconciliation rule: Event verification metadata distinguishes recorded event and independently supplied committed operation receipt; equal identifiers alone are not effect proof.

# Integration

```text
Scoped source operation and verified change
   ↓
Database event_binding/event_commitment_consistency
   ↓
Outbox, consumer inbox and replay
```

# Scalability

No semantic limit is imposed on qualified event_binding records. Use scoped configurable compute, byte and storage budgets. Return explicit incomplete coverage rather than truncating required evidence.

# Determinism

Use pinned versions, deterministic typed semantics and stable ordering. Arrival order, current wall clock, and backend defaults do not change meaning.

# Resource safety

Use Safe Rust with scoped workers, fallible reservations, and one owner per cursor/handle. Release scarce resources exactly once and avoid sensitive diagnostic payloads.

# Errors

Separate unsupported capability, invalid input, refused scope, unverified coverage and budget exhaustion. Preserve the last qualified result on error.

# Serialization

Use versioned fields for event, source occurrence, original operation, claim epoch and commit reference. Keep absent, null, zero, and unsupported distinct where semantically relevant.

# Testing

Historical named case `DB93-06` (NotRun), exact verified owner master line 4681; [owner master](../../../DATABASE-DESIGN.md).

File-specific proposed acceptance (NotRun): Fake event E relates operation O but owner receipt absent; report event observed and commitment unknown.

DB93-06 (NotRun), in the [owning master](../../../DATABASE-DESIGN.md). Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.

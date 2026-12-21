# Ownership

This file owns event persistence verification within the Database adapter’s event_binding boundary. Its planned source is named in the [owning master](../../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact planned placement: [pinned master](../../../DATABASE-DESIGN.md) at source line 2597; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Common types, accounting calculations, ledger validation, organization authority or Runtime lifecycle.

# Invariants

Kill process between source and transport and validate original-key replay and single effect.

Reconciliation rule: Persistence verification report requires independently observed stored event reference, not transport acknowledgment alone.

# Integration

```text
Scoped source operation and verified change
   ↓
Database event_binding/event_persistence_verification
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

File-specific proposed acceptance (NotRun): Fake event enqueue acknowledgment exists but stored record absent from observed inventory; mark persistence incomplete.

DB93-06 (NotRun), in the [owning master](../../../DATABASE-DESIGN.md). Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.

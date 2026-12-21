# Ownership

This file owns stream cancellation within the Database adapter’s streaming boundary. Its planned source is named in the [owning master](../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact planned location: [pinned master](../../DATABASE-DESIGN.md) line 1721; design only, not implementation or execution evidence.

# Does not own

This file does not own Common types, accounting calculations, ledger validation, organization authority or Runtime lifecycle.

# Invariants

Stop new fetches and release held snapshot only when active consumers relinquish borrowed data.

Reconciliation rule: Cancellation observation is distinct from completed delivery and leaves last independently confirmed checkpoint intact.

# Integration

```text
Stable cut and acknowledged demand
   ↓
Database streaming/stream_cancellation
   ↓
Bounded adapter stream and read consumer
```

# Scalability

No semantic limit is imposed on qualified streaming records. Use scoped configurable compute, byte and storage budgets. Return explicit incomplete coverage rather than truncating required evidence.

# Determinism

Use pinned versions, deterministic typed semantics and stable ordering. Arrival order, current wall clock, and backend defaults do not change meaning.

# Resource safety

Use Safe Rust with scoped workers, fallible reservations, and one owner per cursor/handle. Release scarce resources exactly once and avoid sensitive diagnostic payloads.

# Errors

Separate unsupported capability, invalid input, refused scope, unverified coverage and budget exhaustion. Preserve the last qualified result on error.

# Serialization

Use versioned fields for stream type, source cut, segment bounds, byte credits and durable read cursor. Keep absent, null, zero, and unsupported distinct where semantically relevant.

# Testing

Historical named case `DB92-04` (NotRun), verified [catalogue](../../DATABASE-DESIGN.md) line 4667.

File-specific proposed acceptance (NotRun): After confirmed page C2, request cancellation while C3 is pending; report cancelled or pending cancellation without asserting C3 complete.

DB92-04 (NotRun), in the [owning master](../../DATABASE-DESIGN.md). Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.

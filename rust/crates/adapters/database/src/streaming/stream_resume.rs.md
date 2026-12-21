# Ownership

This file owns stream resume within the Database adapter’s streaming boundary. Its planned source is named in the [owning master](../../DATABASE-DESIGN.md) at 2187ba166dcc, not implemented at that pin.

Exact planned location: [pinned master](../../DATABASE-DESIGN.md) line 1720; design only, not implementation or execution evidence.

# Does not own

This file does not own Common types, accounting calculations, ledger validation, organization authority or Runtime lifecycle.

# Invariants

Require matching cut, prefix evidence and generation before reuse.

Reconciliation rule: A resume observation references the original stream and confirmed checkpoint; changed revision cannot be labeled continuation of original cut.

# Integration

```text
Stable cut and acknowledged demand
   ↓
Database streaming/stream_resume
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

File-specific proposed acceptance (NotRun): S1 checkpoint C4 references cut R6; supplied resume result refers to cut R7. Expect mismatch or explicit new stream rather than continued S1.

DB92-04 (NotRun), in the [owning master](../../DATABASE-DESIGN.md). Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.
